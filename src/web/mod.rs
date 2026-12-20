pub mod bots;
pub mod console;
pub mod db;
pub mod routes;
pub mod security;
pub mod state;
pub mod vectordb;

use crate::agent::TrainableAgent;
use crate::context_agent::ContextAgent;
use crate::knowledge::KnowledgeBase;
use crate::match_agent::MatchAgent;
use crate::tfidf_agent::TfidfAgent;
use bots::scheduler::BotScheduler;
use console::ConsoleState;
use db::Database;
use state::{AgentWrapper, AppState, SharedState};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tokio::sync::RwLock;

fn build_main_router(state: SharedState) -> axum::Router {
    axum::Router::new()
        .route("/", axum::routing::get(routes::index))
        .route("/api/status", axum::routing::get(routes::status))
        .route("/api/query", axum::routing::post(routes::query))
        .route(
            "/api/agent/switch",
            axum::routing::post(routes::switch_agent),
        )
        .route("/api/knowledge", axum::routing::get(routes::list_knowledge))
        .route(
            "/api/knowledge/add",
            axum::routing::post(routes::add_knowledge),
        )
        .route(
            "/api/knowledge/:index",
            axum::routing::delete(routes::delete_knowledge),
        )
        .route(
            "/api/knowledge/save",
            axum::routing::post(routes::save_knowledge),
        )
        .route(
            "/api/knowledge/load",
            axum::routing::post(routes::load_knowledge),
        )
        .route("/api/pdf/upload", axum::routing::post(routes::upload_pdf))
        .route(
            "/api/settings",
            axum::routing::get(routes::get_settings).post(routes::update_settings),
        )
        .route("/api/guide", axum::routing::get(routes::get_guide))
        .route(
            "/api/translations/:lang",
            axum::routing::get(routes::get_translations),
        )
        .route(
            "/api/chats",
            axum::routing::get(routes::list_chats).post(routes::create_chat),
        )
        .route(
            "/api/chats/:id/messages",
            axum::routing::get(routes::get_chat_messages),
        )
        .route("/api/chats/:id", axum::routing::delete(routes::delete_chat))
        .route(
            "/api/chats/:id/archive",
            axum::routing::post(routes::archive_chat),
        )
        .route(
            "/api/bots",
            axum::routing::get(bots::routes::list_bots).post(bots::routes::create_bot),
        )
        .route(
            "/api/bots/:id",
            axum::routing::get(bots::routes::get_bot)
                .put(bots::routes::update_bot)
                .delete(bots::routes::delete_bot),
        )
        .route(
            "/api/bots/:id/start",
            axum::routing::post(bots::routes::start_bot),
        )
        .route(
            "/api/bots/:id/stop",
            axum::routing::post(bots::routes::stop_bot),
        )
        .route(
            "/api/bots/:id/runs",
            axum::routing::get(bots::routes::get_bot_runs),
        )
        .route(
            "/api/bots/:bot_id/runs/:run_id/data",
            axum::routing::get(bots::routes::get_run_data),
        )
        .route(
            "/api/data/pending",
            axum::routing::get(bots::routes::get_pending_data),
        )
        .route(
            "/api/data/:id/approve",
            axum::routing::post(bots::routes::approve_data),
        )
        .route(
            "/api/data/:id/reject",
            axum::routing::post(bots::routes::reject_data),
        )
        .route(
            "/api/data/approve-all",
            axum::routing::post(bots::routes::approve_all_data),
        )
        .route(
            "/api/data/approved",
            axum::routing::get(bots::routes::get_approved_data),
        )
        .route(
            "/api/data/add-to-kb",
            axum::routing::post(bots::routes::add_to_kb),
        )
        .route(
            "/api/vectors/stats",
            axum::routing::get(bots::routes::vector_stats),
        )
        .route(
            "/api/vectors/rebuild",
            axum::routing::post(bots::routes::rebuild_vectors),
        )
        .route(
            "/api/training/categories",
            axum::routing::get(routes::list_categories).post(routes::create_category),
        )
        .route(
            "/api/training/categories/:id",
            axum::routing::delete(routes::delete_category),
        )
        .route(
            "/api/training/data",
            axum::routing::get(routes::list_training_data).post(routes::add_training_data),
        )
        .route(
            "/api/training/data/:id",
            axum::routing::delete(routes::delete_training_data),
        )
        .route(
            "/api/training/import",
            axum::routing::post(routes::import_training),
        )
        .route(
            "/api/training/export",
            axum::routing::get(routes::export_training),
        )
        .route("/api/upload/json", axum::routing::post(routes::upload_json))
        .route(
            "/api/files",
            axum::routing::get(routes::list_files).delete(routes::delete_file),
        )
        .route("/api/files/read", axum::routing::get(routes::read_file))
        .route("/api/files/write", axum::routing::post(routes::write_file))
        .route("/api/files/mkdir", axum::routing::post(routes::mkdir))
        .route(
            "/api/files/rename",
            axum::routing::post(routes::rename_file),
        )
        .route("/api/files/copy", axum::routing::post(routes::copy_file))
        .route(
            "/api/files/db/tables",
            axum::routing::get(routes::db_tables),
        )
        .route("/api/files/db/query", axum::routing::get(routes::db_query))
        .route(
            "/api/files/db/execute",
            axum::routing::post(routes::db_execute),
        )
        .route(
            "/api/vectors/collections",
            axum::routing::get(routes::list_vector_collections)
                .post(routes::create_vector_collection),
        )
        .route(
            "/api/vectors/collections/:id",
            axum::routing::delete(routes::delete_vector_collection),
        )
        .route(
            "/api/vectors/entries",
            axum::routing::get(routes::list_vector_entries).post(routes::add_vector_entry),
        )
        .route(
            "/api/vectors/entries/:id",
            axum::routing::delete(routes::delete_vector_entry),
        )
        .route(
            "/api/vectors/search",
            axum::routing::post(routes::vector_search),
        )
        .route(
            "/api/import/tatoeba",
            axum::routing::post(routes::import_tatoeba),
        )
        .fallback(axum::routing::get(routes::StaticAsset::serve))
        .with_state(state)
}

struct ServerReset;

impl ServerReset {
    fn agents(kb: &KnowledgeBase) -> Vec<AgentWrapper> {
        let mut tfidf = TfidfAgent::new();
        tfidf.train(kb.get_examples());
        let mut exact = MatchAgent::new_exact();
        exact.train(kb.get_examples());
        let mut fuzzy = MatchAgent::new_fuzzy();
        fuzzy.train(kb.get_examples());
        let mut context = ContextAgent::new(TfidfAgent::new(), 5);
        context.train(kb.get_examples());
        vec![
            AgentWrapper::Tfidf(tfidf),
            AgentWrapper::Exact(exact),
            AgentWrapper::Fuzzy(fuzzy),
            AgentWrapper::Context(context),
        ]
    }

    fn active_agents() -> Vec<String> {
        ["tfidf", "exact", "fuzzy", "context"]
            .into_iter()
            .map(str::to_owned)
            .collect()
    }

    async fn run(console: &ConsoleState, state: &SharedState) -> bool {
        console.push_log("warn", "Deleting airust.db...").await;
        let _ = std::fs::remove_file("airust.db");
        console.push_log("info", "Reinitializing...").await;
        let database = match Database::open("airust.db") {
            Ok(database) => Arc::new(database),
            Err(error) => {
                console
                    .push_log(
                        "error",
                        &format!("Reset failed; airust.db could not be opened: {error}"),
                    )
                    .await;
                return false;
            }
        };
        let knowledge_base = KnowledgeBase::from_embedded();
        let agents = Self::agents(&knowledge_base);
        let scheduler = BotScheduler::new(database.clone());
        let mut s = state.write().await;
        s.agents = agents;
        s.active_agents = Self::active_agents();
        s.knowledge_base = knowledge_base;
        s.db = database;
        s.scheduler = scheduler;
        true
    }

    async fn announce(console: &ConsoleState, message: &str) {
        console.push_log("info", message).await;
        let _ = console.tx.send(console::LogEntry {
            timestamp: chrono::Utc::now().format("%H:%M:%S").to_string(),
            level: "info".to_string(),
            message: "__reset__".to_string(),
        });
    }
}

pub async fn start_server(port: u16, show_landing: bool) {
    let Some(console_port) = port.checked_add(1).filter(|_| port > 0) else {
        eprintln!("AIRust requires a port between 1 and 65534; the console uses port+1.");
        return;
    };
    let bind_ip: std::net::IpAddr = match std::env::var("AIRUST_BIND_ADDR")
        .unwrap_or_else(|_| "127.0.0.1".to_owned())
        .parse()
    {
        Ok(address) => address,
        Err(error) => {
            eprintln!("Invalid AIRUST_BIND_ADDR: {}", error);
            return;
        }
    };
    let security = match security::SecurityConfig::from_environment(bind_ip, port) {
        Ok(config) => Arc::new(config),
        Err(error) => {
            eprintln!("Invalid server security configuration: {error}");
            return;
        }
    };

    let (cmd_tx, mut cmd_rx) = tokio::sync::mpsc::channel::<console::ServerCommand>(8);
    let server_running = Arc::new(AtomicBool::new(false));

    let console = ConsoleState::new(cmd_tx, server_running.clone());
    console.push_log("info", "Initializing AIRust...").await;

    let database = Database::open("airust.db").expect("Failed to open database");
    let db = Arc::new(database);
    console
        .push_log("info", "Database loaded (airust.db)")
        .await;

    let kb = KnowledgeBase::from_embedded();
    let kb_size = kb.get_examples().len();

    let scheduler = BotScheduler::new(db.clone());

    let state: SharedState = Arc::new(RwLock::new(AppState {
        agents: ServerReset::agents(&kb),
        active_agents: ServerReset::active_agents(),
        knowledge_base: kb,
        db: db.clone(),
        scheduler,
        show_landing,
    }));

    {
        let mut s = state.write().await;
        if let Err(e) = routes::rebuild_kb_from_db_public(&mut s) {
            eprintln!("Warning: Could not load training data from DB: {}", e);
            console
                .push_log("warn", &format!("Could not load training data: {}", e))
                .await;
        }
    }

    console
        .push_log("info", &format!("Knowledge base: {} examples", kb_size))
        .await;

    let console_for_ws = console.clone();
    let console_security = security.clone();
    tokio::spawn(async move {
        let console_app = axum::Router::new()
            .route("/ws/console", axum::routing::get(console::ws_console))
            .layer(axum::Extension(console_for_ws))
            .layer(axum::middleware::from_fn_with_state(
                (console_security, true),
                security::protect,
            ));

        let addr = std::net::SocketAddr::new(bind_ip, console_port);
        let listener = match tokio::net::TcpListener::bind(addr).await {
            Ok(l) => l,
            Err(e) => {
                eprintln!("Failed to bind console port {}: {}", console_port, e);
                return;
            }
        };
        let _ = axum::serve(listener, console_app).await;
    });

    console
        .push_log(
            "info",
            &format!("Console on ws://localhost:{}", console_port),
        )
        .await;

    let mut should_start = true;

    loop {
        if should_start {
            let app = build_main_router(state.clone())
                .layer(axum::extract::DefaultBodyLimit::max(8 * 1024 * 1024))
                .layer(axum::middleware::from_fn_with_state(
                    (security.clone(), false),
                    security::protect,
                ));

            let addr = std::net::SocketAddr::new(bind_ip, port);
            let listener = match tokio::net::TcpListener::bind(addr).await {
                Ok(l) => l,
                Err(e) => {
                    console
                        .push_log("error", &format!("Cannot bind port {}: {}", port, e))
                        .await;
                    eprintln!("Error: Cannot bind to port {}: {}", port, e);
                    should_start = false;
                    continue;
                }
            };

            server_running.store(true, Ordering::SeqCst);
            console
                .push_log(
                    "info",
                    &format!("Server listening on http://localhost:{}", port),
                )
                .await;
            println!("AIRust web server running at http://localhost:{}", port);

            let (shutdown_tx, shutdown_rx) = tokio::sync::oneshot::channel::<()>();
            let mut shutdown_tx = Some(shutdown_tx);

            let mut server_handle = tokio::spawn(async move {
                axum::serve(listener, app)
                    .with_graceful_shutdown(async {
                        let _ = shutdown_rx.await;
                    })
                    .await
            });

            loop {
                tokio::select! {
                    cmd = cmd_rx.recv() => {
                        match cmd {
                            Some(console::ServerCommand::Restart) => {
                                if let Some(tx) = shutdown_tx.take() { let _ = tx.send(()); }
                                let _ = server_handle.await;
                                server_running.store(false, Ordering::SeqCst);
                                console.push_log("info", "Restarting...").await;
                                should_start = true;
                                break;
                            }
                            Some(console::ServerCommand::Reset) => {
                                if let Some(tx) = shutdown_tx.take() { let _ = tx.send(()); }
                                let _ = server_handle.await;
                                server_running.store(false, Ordering::SeqCst);
                                if !ServerReset::run(&console, &state).await {
                                    should_start = false;
                                    break;
                                }
                                console.push_log("info", &format!("Knowledge base: {} examples", state.read().await.knowledge_base.get_examples().len())).await;
                                ServerReset::announce(&console, "Reset complete, restarting server...").await;
                                should_start = true;
                                break;
                            }
                            _ => continue,
                        }
                    }
                    result = &mut server_handle => {
                        server_running.store(false, Ordering::SeqCst);
                        match result {
                            Ok(Ok(())) => console.push_log("warn", "Server exited").await,
                            Ok(Err(e)) => console.push_log("error", &format!("Server error: {}", e)).await,
                            Err(e) => console.push_log("error", &format!("Server panic: {}", e)).await,
                        }
                        should_start = false;
                        break;
                    }
                }
            }
        } else {
            match cmd_rx.recv().await {
                Some(console::ServerCommand::Restart) => {
                    should_start = true;
                }
                Some(console::ServerCommand::Reset) => {
                    should_start = ServerReset::run(&console, &state).await;
                    if should_start {
                        ServerReset::announce(&console, "Reset complete, starting server...").await;
                    }
                }
                _ => {}
            }
        }
    }
}

#[cfg(test)]
mod router_tests {
    use super::*;
    use axum::body::{to_bytes, Body};
    use axum::http::{header, Request, StatusCode};
    use axum::response::Response;
    use std::{collections::BTreeMap, convert::Infallible, future::poll_fn};

    async fn router_response(
        mut app: impl axum::ServiceExt<Request<Body>, Response = Response, Error = Infallible>,
        request: Request<Body>,
    ) -> Response {
        poll_fn(|cx| app.poll_ready(cx)).await.unwrap();
        app.call(request).await.unwrap()
    }

    async fn terminal_status(app: axum::Router, bearer: Option<&str>) -> Response {
        let mut request = Request::get("/api/status").header(header::HOST, "localhost:7070");
        if let Some(bearer) = bearer {
            request = request.header(header::AUTHORIZATION, format!("Bearer {bearer}"));
        }
        router_response(app, request.body(Body::empty()).unwrap()).await
    }

    #[tokio::test]
    async fn bot_runs_project_legacy_errors_without_rewriting_rows() {
        use bots::models::BotConfig;

        let (_directory, state) = state::AppState::for_tests(&["example"]);
        let db = state.read().await.db.clone();
        let bot = db
            .create_bot("Crawler", "crawler", &BotConfig::default())
            .unwrap();
        let cases = [
            (Some("Fetch error: https://example.invalid/path?secret=fixture"), Some("Fetch error")),
            (Some("Hash check error: /private/fixture.sqlite"), Some("Hash check error")),
            (Some("<fixture>"), Some("details omitted")),
            (Some("Stopped by request"), Some("Stopped by request")),
            (Some("Task error: bot work did not complete"), Some("Task error: bot work did not complete")),
            (
                Some("Crawler requires a successful response; redirects are disabled (404 Not Found)"),
                Some("Crawler requires a successful response; redirects are disabled (404)"),
            ),
            (None, None),
        ];
        for (raw, _) in cases {
            let run = db.create_bot_run(bot).unwrap();
            db.finish_bot_run(
                run,
                if raw.is_some() { "error" } else { "success" },
                7,
                3,
                raw,
            )
            .unwrap();
        }
        let runs = db.get_bot_runs(bot).unwrap();
        let mut expected = serde_json::to_value(runs).unwrap();
        for (run, (raw, safe)) in expected
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .zip(cases.into_iter().rev())
        {
            assert_eq!(run["error_msg"], serde_json::json!(raw));
            run["error_msg"] = serde_json::json!(safe);
        }
        let request = Request::get(format!("/api/bots/{bot}/runs"))
            .header(header::HOST, "localhost:7070")
            .body(Body::empty())
            .unwrap();
        let response = router_response(protected_router(state, None), request).await;
        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), 4096).await.unwrap();
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(&body).unwrap(),
            expected
        );
        for (run, (raw, _)) in db
            .get_bot_runs(bot)
            .unwrap()
            .iter()
            .zip(cases.into_iter().rev())
        {
            assert_eq!(run.error_msg.as_deref(), raw);
        }
    }

    fn protected_router(state: SharedState, token: Option<&str>) -> axum::Router {
        let security = security::SecurityConfig::new(
            "127.0.0.1".parse().unwrap(),
            7070,
            token.map(str::to_owned),
            vec![],
            false,
        )
        .unwrap();
        build_main_router(state).layer(axum::middleware::from_fn_with_state(
            (Arc::new(security), false),
            security::protect,
        ))
    }

    #[tokio::test]
    async fn translations_endpoint_reports_the_package_version_for_a_0_6_11_database() {
        let directory = tempfile::tempdir().unwrap();
        std::fs::write(
            directory.path().join("airust.db"),
            include_bytes!("../../tests/fixtures/compat-0.6.11/airust.db"),
        )
        .unwrap();
        let state = state::AppState::restarted_for_tests(&directory);
        let request = Request::get("/api/translations/en")
            .header(header::HOST, "localhost:7070")
            .body(Body::empty())
            .unwrap();
        let response = router_response(protected_router(state, None), request).await;
        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), 1 << 20).await.unwrap();
        let map: BTreeMap<String, String> = serde_json::from_slice(&body).unwrap();
        assert_eq!(map["landing.badge.version"], format!("v{}", crate::VERSION));
    }

    #[tokio::test]
    async fn terminal_status_checks_bearer_without_creating_a_chat() {
        let token = "test_token_0123456789_abcdefghijk";
        let (_directory, state) = state::AppState::for_tests(&["example"]);
        let protected = protected_router(state.clone(), Some(token));
        for bearer in [None, Some("wrong_token")] {
            let response = terminal_status(protected.clone(), bearer).await;
            assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
            assert_eq!(
                response.headers()[header::CONTENT_TYPE],
                "text/plain; charset=utf-8"
            );
            let body = to_bytes(response.into_body(), 1024).await.unwrap();
            assert_eq!(body.as_ref(), b"Request rejected by server access policy");
        }
        let open = terminal_status(protected_router(state.clone(), None), None).await;
        let authorized = terminal_status(protected, Some(token)).await;
        assert_eq!(open.status(), StatusCode::OK);
        assert_eq!(authorized.status(), StatusCode::OK);
        let open = to_bytes(open.into_body(), 4096).await.unwrap();
        let authorized = to_bytes(authorized.into_body(), 4096).await.unwrap();
        assert_eq!(authorized, open);
        let body: serde_json::Value = serde_json::from_slice(&open).unwrap();
        assert_eq!(body["examples"], 1);
        assert!(state.read().await.db.list_chats(true).unwrap().is_empty());
    }

    #[tokio::test]
    async fn write_routes_enforce_origin_and_fetch_site_without_partial_changes() {
        let matching_origin = "http://localhost:7070";
        for (case, origin, fetch_site, expected_status) in [
            ("same origin", Some(matching_origin), None, StatusCode::OK),
            (
                "HTTPS origin",
                Some("https://localhost:7070"),
                None,
                StatusCode::OK,
            ),
            (
                "foreign origin",
                Some("http://foreign.invalid:7070"),
                None,
                StatusCode::FORBIDDEN,
            ),
            ("opaque origin", Some("null"), None, StatusCode::FORBIDDEN),
            (
                "wrong port",
                Some("http://localhost:7072"),
                None,
                StatusCode::FORBIDDEN,
            ),
            (
                "cross-site",
                Some(matching_origin),
                Some("cross-site"),
                StatusCode::FORBIDDEN,
            ),
            ("headerless loopback", None, None, StatusCode::OK),
        ] {
            let (_directory, state) = AppState::for_tests(&[]);
            let (chat, mut expected_settings, original_chats, example_count) = {
                let state = state.read().await;
                let chat = state.db.create_chat("Origin fixture").unwrap();
                let settings: BTreeMap<_, _> =
                    state.db.get_all_settings().unwrap().into_iter().collect();
                let chats = serde_json::to_value(state.db.list_chats(true).unwrap()).unwrap();
                assert_eq!(settings["theme"], "dark");
                assert!(state
                    .db
                    .training_data_in_insertion_order()
                    .unwrap()
                    .is_empty());
                (
                    chat,
                    settings,
                    chats,
                    state.knowledge_base.get_examples().len(),
                )
            };
            let archive_path = format!("/api/chats/{chat}/archive");
            let multipart = concat!(
                "--fixture\r\nContent-Disposition: form-data; name=\"file\"; filename=\"pairs.tsv\"\r\n",
                "Content-Type: text/plain\r\n\r\nquestion\tanswer\r\n--fixture--\r\n",
            );
            let app = protected_router(state.clone(), None);
            for (path, content_type, body) in [
                (
                    "/api/settings",
                    Some("application/json"),
                    r#"{"theme":"light"}"#,
                ),
                (
                    "/api/import/tatoeba",
                    Some("multipart/form-data; boundary=fixture"),
                    multipart,
                ),
                (archive_path.as_str(), None, ""),
            ] {
                let mut request = Request::post(path).header(header::HOST, "localhost:7070");
                if let Some(content_type) = content_type {
                    request = request.header(header::CONTENT_TYPE, content_type);
                }
                if let Some(origin) = origin {
                    request = request.header(header::ORIGIN, origin);
                }
                if let Some(fetch_site) = fetch_site {
                    request = request.header("sec-fetch-site", fetch_site);
                }
                let response = router_response(
                    app.clone(),
                    request.body(Body::from(body.to_owned())).unwrap(),
                )
                .await;
                assert_eq!(response.status(), expected_status, "{case} {path}");
                if expected_status == StatusCode::FORBIDDEN {
                    let body = to_bytes(response.into_body(), 1024).await.unwrap();
                    assert_eq!(body.as_ref(), b"Request rejected by server access policy");
                }
            }

            let state = state.read().await;
            let chats = state.db.list_chats(true).unwrap();
            let imported = state.db.training_data_in_insertion_order().unwrap();
            assert_eq!(
                state.knowledge_base.get_examples().len(),
                example_count + usize::from(expected_status == StatusCode::OK),
                "{case}"
            );
            if expected_status == StatusCode::OK {
                expected_settings.insert("theme".into(), "light".into());
                assert_eq!(chats.len(), 1, "{case}");
                assert_eq!(chats[0].id, chat, "{case}");
                assert!(chats[0].archived, "{case}");
                assert_eq!(imported.len(), 1, "{case}");
                assert_eq!(
                    (imported[0].input.as_str(), imported[0].output_text.as_str()),
                    ("question", "answer"),
                    "{case}"
                );
            } else {
                assert_eq!(
                    serde_json::to_value(chats).unwrap(),
                    original_chats,
                    "{case}"
                );
                assert!(imported.is_empty(), "{case}");
            }
            assert_eq!(
                state
                    .db
                    .get_all_settings()
                    .unwrap()
                    .into_iter()
                    .collect::<BTreeMap<_, _>>(),
                expected_settings,
                "{case}"
            );
        }
    }

    struct Probe {
        base: String,
        client: reqwest::Client,
    }

    impl Probe {
        async fn status(&self, method: reqwest::Method, path: &str) -> u16 {
            self.client
                .request(method, format!("{}{}", self.base, path))
                .send()
                .await
                .unwrap()
                .status()
                .as_u16()
        }
    }

    #[test]
    fn the_interface_fallback_answers_only_get_and_head() {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
            .block_on(async {
                let (_directory, state) = state::AppState::for_tests(&[]);
                let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
                let base = format!("http://{}", listener.local_addr().unwrap());
                let router = build_main_router(state);
                let server = tokio::spawn(async move { axum::serve(listener, router).await });
                let probe = Probe {
                    base,
                    client: reqwest::Client::new(),
                };
                assert_eq!(probe.status(reqwest::Method::GET, "/any/page").await, 200);
                assert_eq!(probe.status(reqwest::Method::HEAD, "/any/page").await, 200);
                assert_eq!(probe.status(reqwest::Method::GET, "/app.js").await, 200);
                assert_eq!(
                    probe.status(reqwest::Method::GET, "/api/unknown").await,
                    404
                );
                for method in [
                    reqwest::Method::POST,
                    reqwest::Method::PUT,
                    reqwest::Method::DELETE,
                ] {
                    assert_eq!(
                        probe.status(method.clone(), "/any/page").await,
                        405,
                        "{method}"
                    );
                    assert_eq!(
                        probe.status(method.clone(), "/app.js").await,
                        405,
                        "{method}"
                    );
                }
                server.abort();
            });
    }
}
