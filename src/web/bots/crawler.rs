use sha2::{Digest, Sha256};
use std::future::Future;
use std::io::Write;
use std::sync::Arc;
use tokio::sync::watch;

use super::models::{BotConfig, RunOutcome};
use super::scheduler::BotScheduler;
use crate::web::db::Database;

pub struct CrawlerBot;

#[derive(Debug, Clone)]
pub struct CrawledPage {
    pub url: String,
    pub title: String,
    pub content: String,
    pub content_hash: String,
}

impl CrawlerBot {
    pub async fn run(
        config: &BotConfig,
        db: &Arc<Database>,
        run_id: i64,
    ) -> Result<(i64, i64), String> {
        let (_sender, mut stop) = watch::channel(false);
        Self::run_until_stopped(config, db, run_id, &mut stop)
            .await
            .map(RunOutcome::counts)
    }

    pub(super) async fn run_until_stopped(
        config: &BotConfig,
        db: &Database,
        run_id: i64,
        stop: &mut watch::Receiver<bool>,
    ) -> Result<RunOutcome, String> {
        Self::run_with_fetch(config, db, run_id, stop, |url, links| async move {
            Self::fetch_page(&url, links).await
        })
        .await
    }

    async fn until_stopped<T>(
        stop: &mut watch::Receiver<bool>,
        work: impl Future<Output = T>,
    ) -> Option<T> {
        if *stop.borrow() {
            return None;
        }
        tokio::select! {
            biased;
            result = work => Some(result),
            _ = stop.wait_for(|requested| *requested) => None,
        }
    }

    async fn run_with_fetch<F>(
        config: &BotConfig,
        db: &Database,
        run_id: i64,
        stop: &mut watch::Receiver<bool>,
        mut fetch: impl FnMut(String, bool) -> F,
    ) -> Result<RunOutcome, String>
    where
        F: Future<Output = Result<(CrawledPage, Vec<String>), String>>,
    {
        if *stop.borrow() {
            return Ok(RunOutcome::Stopped(0, 0));
        }
        if config.max_depth > 5 {
            return Err("Crawler depth is limited to 5".to_owned());
        }
        let mut items_found: i64 = 0;
        let mut items_added: i64 = 0;

        match config.mode.as_str() {
            "links_follow" => {
                let mut visited = std::collections::HashSet::new();
                let mut queue = vec![(config.url.clone(), 0u32)];

                while let Some((url, depth)) = queue.pop() {
                    if depth > config.max_depth || visited.contains(&url) {
                        continue;
                    }
                    if visited.len() >= 100 {
                        break;
                    }
                    visited.insert(url.clone());

                    let Some(page) =
                        Self::until_stopped(stop, fetch(url.clone(), depth < config.max_depth))
                            .await
                    else {
                        return Ok(RunOutcome::Stopped(items_found, items_added));
                    };
                    match page {
                        Ok((page, links)) => {
                            items_found += 1;
                            let inserted = db.insert_raw_data(
                                run_id,
                                Some(&page.url),
                                Some(&page.title),
                                &page.content,
                                &page.content_hash,
                            )?;
                            if inserted > 0 {
                                items_added += 1;
                            }

                            for link in links {
                                if !visited.contains(&link) {
                                    queue.push((link, depth + 1));
                                }
                            }

                            let delay = tokio::time::sleep(std::time::Duration::from_millis(
                                config.rate_limit_ms.clamp(100, 30_000),
                            ));
                            if Self::until_stopped(stop, delay).await.is_none() {
                                return Ok(RunOutcome::Stopped(items_found, items_added));
                            }
                        }
                        Err(e) => {
                            let _ = writeln!(
                                std::io::stderr(),
                                "Crawl error: {}",
                                BotScheduler::run_error_diagnostic(&e)
                            );
                        }
                    }
                }
            }
            _ => {
                let Some(page) = Self::until_stopped(stop, fetch(config.url.clone(), false)).await
                else {
                    return Ok(RunOutcome::Stopped(0, 0));
                };
                let (page, _) = page?;
                items_found = 1;
                let inserted = db.insert_raw_data(
                    run_id,
                    Some(&page.url),
                    Some(&page.title),
                    &page.content,
                    &page.content_hash,
                )?;
                if inserted > 0 {
                    items_added = 1;
                }
            }
        }

        Ok(RunOutcome::Finished(items_found, items_added))
    }

    async fn fetch_page(
        url: &str,
        follow_links: bool,
    ) -> Result<(CrawledPage, Vec<String>), String> {
        let html = fetch_public_html(url).await?;

        let document = scraper::Html::parse_document(&html);

        let title_selector = scraper::Selector::parse("title").unwrap();
        let title = document
            .select(&title_selector)
            .next()
            .map(|el| el.text().collect::<String>())
            .unwrap_or_default();

        let body_selector = scraper::Selector::parse("body").unwrap();
        let skip_tags = [
            "script", "style", "nav", "header", "footer", "noscript", "aside", "form", "button",
            "svg", "canvas", "iframe", "select", "input",
        ];

        let mut text_parts = Vec::new();
        if let Some(body) = document.select(&body_selector).next() {
            Self::extract_text(body, &skip_tags, &mut text_parts);
        }

        let raw_content = text_parts.join("\n").trim().to_string();
        let content = Self::clean_text(&raw_content);

        if content.is_empty() {
            return Err("Content empty after cleaning (likely binary data)".to_string());
        }

        let mut hasher = Sha256::new();
        hasher.update(content.as_bytes());
        let content_hash = format!("{:x}", hasher.finalize());

        let links = if follow_links {
            Self::extract_links(url, &document)
        } else {
            Vec::new()
        };

        Ok((
            CrawledPage {
                url: url.to_string(),
                title,
                content,
                content_hash,
            },
            links,
        ))
    }

    fn clean_text(raw: &str) -> String {
        let total_chars = raw.chars().count();
        if total_chars > 0 {
            let replacement_count = raw.chars().filter(|&c| c == '\u{FFFD}').count();
            if replacement_count as f64 / total_chars as f64 > 0.10 {
                return String::new();
            }

            let non_printable = raw
                .chars()
                .filter(|c| {
                    !c.is_alphanumeric()
                        && !c.is_whitespace()
                        && !c.is_ascii_punctuation()
                        && *c != 'ä'
                        && *c != 'ö'
                        && *c != 'ü'
                        && *c != 'Ä'
                        && *c != 'Ö'
                        && *c != 'Ü'
                        && *c != 'ß'
                        && *c != 'é'
                        && *c != 'è'
                        && *c != 'à'
                        && *c != 'ñ'
                })
                .count();
            if non_printable as f64 / total_chars as f64 > 0.10 {
                return String::new();
            }
        }

        let junk_patterns = [
            "Bild wird geladen",
            "Cookie",
            "cookie",
            "Loading...",
            "loading...",
            "Accept all",
            "Alle akzeptieren",
            "Alle ablehnen",
            "Mehr erfahren",
            "Read more",
            "JavaScript",
            "javascript",
            "Enable JavaScript",
            "Zur Hauptnavigation",
            "Zum Inhalt springen",
            "Skip to content",
            "Skip to main",
        ];

        let lines: Vec<String> = raw
            .lines()
            .map(|line| {
                let mut result = String::new();
                let mut prev_space = false;
                for c in line.trim().chars() {
                    if c.is_whitespace() {
                        if !prev_space {
                            result.push(' ');
                            prev_space = true;
                        }
                    } else {
                        result.push(c);
                        prev_space = false;
                    }
                }
                result
            })
            .filter(|line| {
                if line.len() < 3 {
                    return false;
                }

                for pattern in &junk_patterns {
                    if line.contains(pattern) {
                        return false;
                    }
                }
                true
            })
            .collect();

        let mut result = String::new();
        let mut prev_empty = false;
        for line in &lines {
            if line.trim().is_empty() {
                if !prev_empty {
                    result.push('\n');
                    prev_empty = true;
                }
            } else {
                result.push_str(line);
                result.push('\n');
                prev_empty = false;
            }
        }

        result.trim().to_string()
    }

    fn extract_text(element: scraper::ElementRef, skip_tags: &[&str], parts: &mut Vec<String>) {
        for child in element.children() {
            match child.value() {
                scraper::Node::Text(text) => {
                    let t = text.trim();
                    if !t.is_empty() {
                        parts.push(t.to_string());
                    }
                }
                scraper::Node::Element(el) if !skip_tags.contains(&el.name()) => {
                    if let Some(child_ref) = scraper::ElementRef::wrap(child) {
                        Self::extract_text(child_ref, skip_tags, parts);
                    }
                }
                _ => {}
            }
        }
    }

    fn extract_links(base_url: &str, document: &scraper::Html) -> Vec<String> {
        let Ok(base) = url::Url::parse(base_url) else {
            return Vec::new();
        };
        let selector = scraper::Selector::parse("a[href]").unwrap();
        document
            .select(&selector)
            .filter_map(|element| base.join(element.value().attr("href")?).ok())
            .filter(|url| url.host() == base.host())
            .take(100)
            .map(|url| url.to_string())
            .collect()
    }
}

pub fn public_address(address: std::net::IpAddr) -> bool {
    match address {
        std::net::IpAddr::V4(ip) => {
            let [a, b, c, _] = ip.octets();
            !ip.is_private()
                && !ip.is_loopback()
                && !ip.is_link_local()
                && !ip.is_multicast()
                && !ip.is_broadcast()
                && !ip.is_documentation()
                && !ip.is_unspecified()
                && a != 0
                && a < 240
                && ip.octets() != [168, 63, 129, 16]
                && !(a == 100 && (64..=127).contains(&b))
                && !(a == 192 && b == 0 && c == 0)
                && !(a == 198 && (18..=19).contains(&b))
        }
        std::net::IpAddr::V6(ip) => {
            if let Some(mapped) = ip.to_ipv4_mapped() {
                return public_address(mapped.into());
            }
            let segments = ip.segments();
            segments[0] & 0xe000 == 0x2000
                && segments[0] != 0x2002
                && !(segments[0] == 0x2001 && segments[1] < 0x0200)
                && !(segments[0] == 0x2001 && segments[1] == 0x0db8)
        }
    }
}

pub fn public_url(value: &str) -> Result<url::Url, String> {
    let url =
        url::Url::parse(value).map_err(|_| "Crawler URL must be an absolute HTTP or HTTPS URL")?;
    if !matches!(url.scheme(), "http" | "https")
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return Err("Crawler URLs require HTTP or HTTPS without credentials".to_owned());
    }
    let host = url.host_str().ok_or("Crawler URL requires a hostname")?;
    if host.eq_ignore_ascii_case("localhost") || host.trim_end_matches('.').ends_with(".localhost")
    {
        return Err("Crawler cannot access local hosts".to_owned());
    }
    if let Ok(address) = host.trim_matches(['[', ']']).parse() {
        if !public_address(address) {
            return Err("Crawler cannot access private or special-purpose addresses".to_owned());
        }
    }
    Ok(url)
}

async fn fetch_public_html(value: &str) -> Result<String, String> {
    let url = public_url(value)?;
    #[cfg(test)]
    if let Ok(html) = tests::REQUESTS.try_with(|requests| tests::fixture(requests, &url)) {
        return html;
    }
    let host = url
        .host_str()
        .ok_or("Missing hostname")?
        .trim_matches(['[', ']']);
    let port = url.port_or_known_default().ok_or("Missing port")?;
    let addresses: Vec<_> = tokio::time::timeout(
        std::time::Duration::from_secs(5),
        tokio::net::lookup_host((host, port)),
    )
    .await
    .map_err(|_| "Crawler DNS lookup timed out")?
    .map_err(|error| format!("DNS lookup failed: {error}"))?
    .collect();
    if addresses.is_empty()
        || addresses
            .iter()
            .any(|address| !public_address(address.ip()))
    {
        return Err("Crawler DNS result contains a private or special-purpose address".to_owned());
    }
    let client = reqwest::Client::builder()
        .no_proxy()
        .resolve_to_addrs(host, &addresses)
        .redirect(reqwest::redirect::Policy::none())
        .user_agent(concat!("AIRust/", env!("CARGO_PKG_VERSION")))
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .map_err(|error| format!("Client error: {error}"))?;
    let mut response = client
        .get(url.clone())
        .send()
        .await
        .map_err(|error| format!("Fetch error: {error}"))?;
    if !response.status().is_success() {
        return Err(format!(
            "Crawler requires a successful response; redirects are disabled ({})",
            response.status()
        ));
    }
    let content_type = response
        .headers()
        .get("content-type")
        .and_then(|value| value.to_str().ok())
        .unwrap_or("");
    if !["text/html", "text/plain", "application/xhtml+xml"]
        .iter()
        .any(|allowed| content_type.starts_with(allowed))
    {
        return Err("Crawler only accepts HTML and plain text".to_owned());
    }
    const LIMIT: usize = 2 * 1024 * 1024;
    if response
        .content_length()
        .is_some_and(|length| length > LIMIT as u64)
    {
        return Err("Crawler response exceeds 2 MiB".to_owned());
    }
    let mut body = Vec::new();
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|error| format!("Read error: {error}"))?
    {
        if body.len().saturating_add(chunk.len()) > LIMIT {
            return Err("Crawler response exceeds 2 MiB".to_owned());
        }
        body.extend_from_slice(&chunk);
    }
    Ok(String::from_utf8_lossy(&body).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::process::{Command, Stdio};
    use std::time::{Duration, Instant};

    const FAILED_URL: &str = "https://crawler.example/denied?token=private-crawl-query-fixture";
    const CRAWL_ERROR_FIXTURE: &str = "AIRUST_CRAWL_ERROR_FIXTURE";

    tokio::task_local! {
        pub(super) static REQUESTS: RefCell<Vec<String>>;
    }

    pub(super) fn fixture(
        requests: &RefCell<Vec<String>>,
        url: &url::Url,
    ) -> Result<String, String> {
        let path = url.path();
        let mut requests = requests.borrow_mut();
        requests.push(path.to_owned());
        let links = match path {
            "/" if requests.len() == 1 => format!(
                "<a href='https://other.example/skip'></a><a href='/first'></a>{}<a href='/second'></a><a href='/overflow'></a>",
                "<a href='/'></a>".repeat(98)
            ),
            "/" => "<a href='/changed'></a>".to_owned(),
            "/first" | "/second" => "<a href='/too-deep'></a>".to_owned(),
            "/with-failure" => format!("<a href='/after-failure'></a><a href='{FAILED_URL}'></a>"),
            "/denied" => return Err(format!("Fetch error: fixture could not read {url}")),
            "/after-failure" => String::new(),
            _ => return Err(format!("unexpected fixture request: {path}")),
        };
        Ok(format!("<html><title>Title {path}</title><body>Stored text for {path}<nav>{links}</nav></body></html>"))
    }

    #[tokio::test]
    async fn follows_the_first_hundred_matching_links_from_the_stored_response() {
        let db = Arc::new(Database::open(":memory:").unwrap());
        let config = BotConfig {
            url: "https://crawler.example/".to_owned(),
            mode: "links_follow".to_owned(),
            max_depth: 1,
            rate_limit_ms: 100,
            ..BotConfig::default()
        };
        let bot = db.create_bot("fixture", "crawler", &config).unwrap();
        let run = db.create_bot_run(bot).unwrap();
        let counts = REQUESTS
            .scope(RefCell::default(), async {
                let counts = CrawlerBot::run(&config, &db, run).await.unwrap();
                REQUESTS.with(|requests| {
                    assert_eq!(*requests.borrow(), ["/", "/second", "/first"]);
                });
                counts
            })
            .await;
        assert_eq!(counts, (3, 3));
        let stored = db.get_raw_data_by_run_id(run).unwrap();
        assert_eq!(stored.len(), 3);
        for (page, path) in stored.iter().zip(["/", "/second", "/first"]) {
            let content = format!("Stored text for {path}");
            assert_eq!(
                page.url.as_ref().unwrap(),
                &format!("https://crawler.example{path}")
            );
            assert_eq!(page.title.as_ref().unwrap(), &format!("Title {path}"));
            assert_eq!(page.content, content);
            assert_eq!(
                page.content_hash,
                format!("{:x}", Sha256::digest(content.as_bytes()))
            );
        }
    }

    #[test]
    fn crawler_logs_page_failure_without_url_and_continues() {
        let mut child = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "web::bots::crawler::tests::crawl_error_fixture",
                "--nocapture",
            ])
            .env(CRAWL_ERROR_FIXTURE, "1")
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let deadline = Instant::now() + Duration::from_secs(30);
        loop {
            match child.try_wait() {
                Ok(Some(_)) => break,
                Ok(None) if Instant::now() < deadline => {
                    std::thread::sleep(Duration::from_millis(10));
                }
                result => {
                    let _ = child.kill();
                    let _ = child.wait();
                    panic!("crawler error fixture did not finish: {result:?}");
                }
            }
        }
        let output = child.wait_with_output().unwrap();
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(output.status.success(), "{stderr}");
        assert!(!stderr.contains(FAILED_URL), "{stderr}");
        assert!(!stderr.contains("private-crawl-query-fixture"), "{stderr}");
        assert_eq!(stderr, "Crawl error: Fetch error\n");
    }

    #[tokio::test]
    async fn crawl_error_fixture() {
        if std::env::var_os(CRAWL_ERROR_FIXTURE).is_none() {
            return;
        }
        let db = Arc::new(Database::open(":memory:").unwrap());
        let config = BotConfig {
            url: "https://crawler.example/with-failure".to_owned(),
            mode: "links_follow".to_owned(),
            max_depth: 1,
            rate_limit_ms: 100,
            ..BotConfig::default()
        };
        let bot = db.create_bot("fixture", "crawler", &config).unwrap();
        let run = db.create_bot_run(bot).unwrap();
        REQUESTS
            .scope(RefCell::default(), async {
                assert_eq!(CrawlerBot::run(&config, &db, run).await.unwrap(), (2, 2));
                REQUESTS.with(|requests| {
                    assert_eq!(
                        *requests.borrow(),
                        ["/with-failure", "/denied", "/after-failure"]
                    );
                });
            })
            .await;
        let pages = db.get_raw_data_by_run_id(run).unwrap();
        assert_eq!(pages.len(), 2);
        assert_eq!(
            pages[1].url.as_deref(),
            Some("https://crawler.example/after-failure")
        );
    }

    #[tokio::test]
    async fn stopped_crawler_drops_a_pending_fetch_and_records_the_stored_page() {
        let db = Arc::new(Database::open(":memory:").unwrap());
        let config = BotConfig {
            url: "https://crawler.example/".to_owned(),
            mode: "links_follow".to_owned(),
            rate_limit_ms: 100,
            ..BotConfig::default()
        };
        let bot = db.create_bot("Crawler", "crawler", &config).unwrap();
        let scheduler = BotScheduler::new(db.clone());
        let worker_db = db.clone();
        let (entered, pending_fetch) = tokio::sync::oneshot::channel();
        scheduler
            .start_run(bot, move || {
                Ok(move |run, mut stop: watch::Receiver<bool>| async move {
                    let mut entered = Some(entered);
                    CrawlerBot::run_with_fetch(&config, &worker_db, run, &mut stop, |url, links| {
                        let entered = if url.ends_with("/pending") {
                            entered.take()
                        } else {
                            None
                        };
                        async move {
                            if let Some(entered) = entered {
                                entered.send(()).unwrap();
                                std::future::pending::<()>().await;
                            }
                            assert!(links);
                            assert_eq!(url, "https://crawler.example/");
                            Ok((
                                CrawledPage {
                                    url,
                                    title: "First".into(),
                                    content: "Stored fixture page".into(),
                                    content_hash: "first".into(),
                                },
                                vec!["https://crawler.example/pending".into()],
                            ))
                        }
                    })
                    .await
                })
            })
            .await
            .unwrap();
        tokio::time::timeout(std::time::Duration::from_secs(5), pending_fetch)
            .await
            .unwrap()
            .unwrap();
        scheduler.stop_bot(bot).await.unwrap();
        tokio::time::timeout(std::time::Duration::from_secs(5), async {
            while scheduler.is_running(bot).await {
                tokio::time::sleep(std::time::Duration::from_millis(1)).await;
            }
        })
        .await
        .expect("crawler did not stop");

        let runs = db.get_bot_runs(bot).unwrap();
        assert_eq!(runs.len(), 1);
        let run = &runs[0];
        assert_eq!(
            (run.status.as_str(), run.error_msg.as_deref()),
            ("error", Some("Stopped by request"))
        );
        assert!(run.finished_at.is_some());
        assert_eq!((run.items_found, run.items_added), (1, 1));
        let pages = db.get_raw_data_by_run_id(run.id).unwrap();
        assert_eq!(pages.len(), 1);
        assert_eq!(pages[0].content, "Stored fixture page");
    }
}
