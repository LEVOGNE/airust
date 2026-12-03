use crate::agent::{ResponseFormat, TrainingExample};
use crate::knowledge::KnowledgeBase;
use once_cell::sync::Lazy;
use regex::Regex;
use std::borrow::Cow;
use std::error::Error;
use std::fmt;
use std::io::Read;
use std::path::{Path, PathBuf};
use unicode_normalization::UnicodeNormalization;

#[path = "pdf_page_tree.rs"]
mod page_tree;

#[cfg(not(test))]
use pdf_oxide::PdfDocument as OpenDocument;
#[cfg(test)]
type OpenDocument = std::rc::Rc<pdf_oxide::PdfDocument>;

static DEHYPHEN: Lazy<Regex> = Lazy::new(|| Regex::new(r"-[\t ]*\r?\n[\t ]*").unwrap());
static SPACES: Lazy<Regex> = Lazy::new(|| Regex::new(r" {2,}").unwrap());
static NEWLINES: Lazy<Regex> = Lazy::new(|| Regex::new(r"\n{3,}").unwrap());
static PAGE_NUMBER: Lazy<Regex> = Lazy::new(|| Regex::new(r"^\s*-?\s*\d{1,4}\s*-?\s*$").unwrap());

fn checked_pdf_call<T, E: fmt::Display>(
    phase: &str,
    call: impl FnOnce() -> Result<T, E>,
) -> Result<T, PdfError> {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(call)) {
        Ok(result) => result.map_err(|e| PdfError::PdfError(format!("{phase}: {e}"))),
        Err(_) => Err(PdfError::PdfError(format!(
            "PDF parser panicked while {phase}; no import result returned"
        ))),
    }
}

#[derive(Debug)]
pub enum PdfError {
    IoError(std::io::Error),
    PdfError(String),
    InvalidPath(String),
    InvalidConfig(String),
}

impl fmt::Display for PdfError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PdfError::IoError(err) => write!(f, "IO Error: {}", err),
            PdfError::PdfError(msg) => write!(f, "PDF Error: {}", msg),
            PdfError::InvalidPath(path) => write!(f, "Invalid Path: {}", path),
            PdfError::InvalidConfig(message) => write!(f, "Invalid PDF configuration: {}", message),
        }
    }
}

impl Error for PdfError {}

impl From<std::io::Error> for PdfError {
    fn from(err: std::io::Error) -> Self {
        PdfError::IoError(err)
    }
}

pub struct PageContent {
    pub page_number: usize,
    pub text: String,
}

#[derive(Debug, Clone)]
pub struct PdfLoaderConfig {
    pub min_chunk_size: usize,

    pub max_chunk_size: usize,

    pub chunk_overlap: usize,

    pub default_weight: f32,

    pub include_metadata: bool,

    pub split_by_sentence: bool,

    pub split_by_paragraph: bool,

    pub clean_text: bool,

    pub remove_page_numbers: bool,

    pub dehyphenate: bool,
}

impl Default for PdfLoaderConfig {
    fn default() -> Self {
        Self {
            min_chunk_size: 50,
            max_chunk_size: 1000,
            chunk_overlap: 200,
            default_weight: 1.0,
            include_metadata: true,
            split_by_sentence: true,
            split_by_paragraph: true,
            clean_text: true,
            remove_page_numbers: true,
            dehyphenate: true,
        }
    }
}

impl PdfLoaderConfig {
    pub fn validate(&self) -> Result<(), PdfError> {
        if self.max_chunk_size == 0 || self.min_chunk_size > self.max_chunk_size {
            return Err(PdfError::InvalidConfig(
                "require 0 <= min_chunk_size <= max_chunk_size and max_chunk_size > 0".to_owned(),
            ));
        }
        if self.chunk_overlap >= self.max_chunk_size {
            return Err(PdfError::InvalidConfig(
                "chunk_overlap must be smaller than max_chunk_size".to_owned(),
            ));
        }
        if !self.default_weight.is_finite() || self.default_weight < 0.0 {
            return Err(PdfError::InvalidConfig(
                "default_weight must be finite and nonnegative".to_owned(),
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PdfImportLimits {
    max_file_bytes: u64,
    max_pages: usize,
    max_text_bytes: usize,
    max_chunks: usize,
}

impl Default for PdfImportLimits {
    fn default() -> Self {
        Self {
            max_file_bytes: 256 * 1024 * 1024,
            max_pages: 20000,
            max_text_bytes: 64 * 1024 * 1024,
            max_chunks: 100000,
        }
    }
}

impl PdfImportLimits {
    pub fn new(
        max_file_bytes: u64,
        max_pages: usize,
        max_text_bytes: usize,
        max_chunks: usize,
    ) -> Result<Self, PdfError> {
        if max_file_bytes == 0
            || max_file_bytes >= usize::MAX as u64
            || max_pages == 0
            || max_text_bytes == 0
            || max_chunks == 0
        {
            return Err(PdfError::InvalidConfig("PDF import limits must be positive and the file limit must leave room for one overflow-detection byte".to_owned()));
        }
        Ok(Self {
            max_file_bytes,
            max_pages,
            max_text_bytes,
            max_chunks,
        })
    }
    pub fn max_file_bytes(&self) -> u64 {
        self.max_file_bytes
    }
    pub fn max_pages(&self) -> usize {
        self.max_pages
    }
    pub fn max_text_bytes(&self) -> usize {
        self.max_text_bytes
    }
    pub fn max_chunks(&self) -> usize {
        self.max_chunks
    }
}

fn pdf_limit(kind: &str) -> PdfError {
    PdfError::PdfError(format!(
        "PDF import limit exceeded: {kind}; no partial import returned"
    ))
}

fn pdf_limit_value(kind: &str, actual: u128, maximum: u128) -> PdfError {
    PdfError::PdfError(format!("PDF import limit exceeded: {kind} ({actual}; maximum {maximum}); no partial import returned"))
}

struct ChunkBudget {
    chunks: usize,
    bytes: usize,
    max_chunks: usize,
    max_bytes: usize,
}

impl ChunkBudget {
    fn new(limits: Option<PdfImportLimits>) -> Self {
        let chunks = limits.map_or(usize::MAX, |l| l.max_chunks);
        let bytes = limits.map_or(usize::MAX, |l| l.max_text_bytes);
        Self {
            chunks,
            bytes,
            max_chunks: chunks,
            max_bytes: bytes,
        }
    }
    fn take(&mut self, text: &str) -> Result<String, PdfError> {
        self.take_bytes(text.len())?;
        Ok(text.to_owned())
    }
    fn take_chars(&mut self, text: &[char]) -> Result<String, PdfError> {
        if self.chunks > 0
            && text
                .len()
                .checked_mul(4)
                .is_some_and(|maximum| self.bytes >= maximum)
        {
            let chunk: String = text.iter().collect();
            self.take_bytes(chunk.len())?;
            return Ok(chunk);
        }
        let bytes = text.iter().map(|c| c.len_utf8()).sum();
        self.take_bytes(bytes)?;
        let mut chunk = String::with_capacity(bytes);
        chunk.extend(text);
        Ok(chunk)
    }
    fn take_bytes(&mut self, length: usize) -> Result<(), PdfError> {
        let chunks = self.chunks.checked_sub(1).ok_or_else(|| {
            pdf_limit_value(
                "chunk count",
                self.max_chunks as u128 + 1,
                self.max_chunks as u128,
            )
        })?;
        let bytes = self.bytes.checked_sub(length).ok_or_else(|| {
            pdf_limit_value(
                "chunk text bytes",
                (self.max_bytes - self.bytes) as u128 + length as u128,
                self.max_bytes as u128,
            )
        })?;
        self.chunks = chunks;
        self.bytes = bytes;
        Ok(())
    }
}

#[derive(Default)]
struct TrimmedWindow {
    first: usize,
    scanned_end: usize,
    last: Option<usize>,
}

impl TrimmedWindow {
    fn get<'a>(&mut self, text: &'a [char], start: usize, end: usize) -> &'a [char] {
        let mut last = end;
        while last > self.scanned_end && text[last - 1].is_whitespace() {
            last -= 1;
        }
        if last > self.scanned_end {
            self.last = Some(last - 1);
        }
        self.scanned_end = end;
        self.first = self.first.max(start);
        while self.first < end && text[self.first].is_whitespace() {
            self.first += 1;
        }
        match self.last {
            Some(last) if self.first <= last => &text[self.first..=last],
            _ => &text[..0],
        }
    }
}

pub struct PdfLoader {
    config: PdfLoaderConfig,
    limits: Option<PdfImportLimits>,
}

impl Default for PdfLoader {
    fn default() -> Self {
        Self::new()
    }
}

impl PdfLoader {
    pub fn new() -> Self {
        Self {
            config: PdfLoaderConfig::default(),
            limits: None,
        }
    }

    pub fn with_config(config: PdfLoaderConfig) -> Self {
        Self {
            config,
            limits: None,
        }
    }

    pub fn with_limits(mut self, limits: PdfImportLimits) -> Self {
        self.limits = Some(limits);
        self
    }

    pub fn pdf_to_knowledge_base<P: AsRef<Path>>(
        &self,
        path: P,
    ) -> Result<KnowledgeBase, PdfError> {
        let examples = self.pdf_to_training_examples(path)?;

        Ok(KnowledgeBase::from_examples(examples))
    }

    pub fn pdf_to_training_examples<P: AsRef<Path>>(
        &self,
        path: P,
    ) -> Result<Vec<TrainingExample>, PdfError> {
        self.config.validate()?;
        let path = path.as_ref();
        if !path.is_file() {
            return Err(PdfError::InvalidPath(path.to_string_lossy().to_string()));
        }

        let (doc, count) = self.open_pages(path)?;
        self.training_examples_from_pages(path, doc, count)
    }

    pub fn pdf_to_knowledge_base_with_preview(
        &self,
        path: &Path,
        maximum: usize,
        preview: impl FnOnce(&[PageContent]),
    ) -> Result<KnowledgeBase, PdfError> {
        Self::validate_preview_maximum(maximum)?;
        self.config.validate()?;
        if !path.is_file() {
            return Err(PdfError::InvalidPath(path.to_string_lossy().to_string()));
        }
        let (doc, count) = self.open_pages(path)?;
        let raw_loader = Self {
            config: PdfLoaderConfig {
                clean_text: false,
                ..self.config.clone()
            },
            limits: self.limits,
        };
        let pages = raw_loader.preview_open_pages(&doc, count, maximum)?;
        preview(&pages);
        drop(pages);
        self.training_examples_from_pages(path, doc, count)
            .map(KnowledgeBase::from_examples)
    }

    fn training_examples_from_pages(
        &self,
        path: &Path,
        doc: OpenDocument,
        count: usize,
    ) -> Result<Vec<TrainingExample>, PdfError> {
        let filename = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();

        let mut chunked_pages = Vec::new();
        let mut budget = ChunkBudget::new(self.limits);
        self.visit_open_pages(&doc, count, |page| {
            let chunks = self.split_text_into_chunks_with_budget(&page.text, &mut budget)?;
            chunked_pages.push((page.page_number, chunks));
            Ok(true)
        })?;
        drop(doc);
        let mut examples = Vec::new();
        for (page_number, chunks) in chunked_pages {
            let mut page_examples = self.chunks_to_training_examples(chunks, &filename);
            for example in &mut page_examples {
                if let Some(metadata) = &mut example.metadata {
                    metadata["page_number"] = serde_json::json!(page_number);
                }
            }
            examples.extend(page_examples);
        }
        if examples.is_empty() {
            return Err(PdfError::PdfError("No usable text was extracted; the PDF may be empty, image-only, or use an unsupported text encoding".to_owned()));
        }
        Ok(examples)
    }

    pub fn extract_pages_from_pdf(&self, path: &Path) -> Result<Vec<PageContent>, PdfError> {
        let mut pages = Vec::new();
        let (doc, count) = self.open_pages(path)?;
        self.visit_open_pages(&doc, count, |page| {
            pages.push(page);
            Ok(true)
        })?;
        Ok(pages)
    }

    pub fn preview_pages_from_pdf(
        &self,
        path: &Path,
        maximum: usize,
    ) -> Result<Vec<PageContent>, PdfError> {
        Self::validate_preview_maximum(maximum)?;
        let (doc, count) = self.open_pages(path)?;
        self.preview_open_pages(&doc, count, maximum)
    }

    fn validate_preview_maximum(maximum: usize) -> Result<(), PdfError> {
        if maximum == 0 {
            return Err(PdfError::InvalidConfig(
                "preview page maximum must be greater than zero".to_owned(),
            ));
        }
        Ok(())
    }

    fn preview_open_pages(
        &self,
        doc: &pdf_oxide::PdfDocument,
        count: usize,
        maximum: usize,
    ) -> Result<Vec<PageContent>, PdfError> {
        let mut pages = Vec::new();
        self.visit_open_pages(doc, count, |page| {
            pages.push(page);
            Ok(pages.len() < maximum)
        })?;
        Ok(pages)
    }

    fn open_pages(&self, path: &Path) -> Result<(OpenDocument, usize), PdfError> {
        self.config.validate()?;
        let doc = if let Some(limits) = self.limits {
            let before = std::fs::metadata(path)?;
            if !before.is_file() {
                return Err(PdfError::InvalidPath(path.to_string_lossy().into_owned()));
            }
            if before.len() > limits.max_file_bytes {
                return Err(pdf_limit_value(
                    "input file bytes",
                    before.len() as u128,
                    limits.max_file_bytes as u128,
                ));
            }
            let file = std::fs::File::open(path)?;
            let metadata = file.metadata()?;
            if !metadata.is_file() {
                return Err(PdfError::InvalidPath(path.to_string_lossy().into_owned()));
            }
            if metadata.len() > limits.max_file_bytes {
                return Err(pdf_limit_value(
                    "input file bytes",
                    metadata.len() as u128,
                    limits.max_file_bytes as u128,
                ));
            }
            let mut bytes = Vec::new();
            file.take(limits.max_file_bytes + 1)
                .read_to_end(&mut bytes)?;
            if bytes.len() as u64 > limits.max_file_bytes {
                return Err(pdf_limit_value(
                    "input file bytes",
                    bytes.len() as u128,
                    limits.max_file_bytes as u128,
                ));
            }
            checked_pdf_call("opening the bounded document snapshot", || {
                pdf_oxide::PdfDocument::from_bytes(bytes)
            })?
        } else {
            checked_pdf_call("opening the document", || {
                pdf_oxide::PdfDocument::open(path)
            })?
        };

        #[cfg(test)]
        let doc = document_lifetime_tests::observe_open(doc);
        let validated_count = checked_pdf_call("validating the page tree", || {
            page_tree::validated_page_count(&doc, self.limits.map(|limits| limits.max_pages))
        })?;
        if validated_count == 0 {
            return Ok((doc, 0));
        }
        let page_count = checked_pdf_call("reading the page count", || doc.page_count())?;
        if page_count != validated_count {
            return Err(PdfError::PdfError(format!(
                "page count mismatch: parser reported {page_count}, validated tree contains {validated_count}; no partial import returned"
            )));
        }
        if let Some(limits) = self.limits {
            if page_count > limits.max_pages {
                return Err(pdf_limit_value(
                    "page count",
                    page_count as u128,
                    limits.max_pages as u128,
                ));
            }
        }
        Ok((doc, page_count))
    }

    fn visit_open_pages(
        &self,
        doc: &pdf_oxide::PdfDocument,
        page_count: usize,
        mut visit: impl FnMut(PageContent) -> Result<bool, PdfError>,
    ) -> Result<(), PdfError> {
        let mut raw_bytes = 0usize;
        let mut cleaned_bytes = 0usize;

        for page_idx in 0..page_count {
            let text = checked_pdf_call(&format!("extracting page {}", page_idx + 1), || {
                doc.extract_text(page_idx)
            })?;
            raw_bytes = raw_bytes
                .checked_add(text.len())
                .ok_or_else(|| pdf_limit("extracted text bytes"))?;
            if let Some(limits) = self.limits {
                if raw_bytes > limits.max_text_bytes {
                    return Err(pdf_limit_value(
                        "extracted text bytes",
                        raw_bytes as u128,
                        limits.max_text_bytes as u128,
                    ));
                }
            }

            if Self::is_garbage_text(&text) {
                continue;
            }

            let cleaned = if self.config.clean_text {
                self.clean_text(&text)
            } else {
                text.trim().to_string()
            };
            cleaned_bytes = cleaned_bytes
                .checked_add(cleaned.len())
                .ok_or_else(|| pdf_limit("cleaned text bytes"))?;
            if let Some(limits) = self.limits {
                if cleaned_bytes > limits.max_text_bytes {
                    return Err(pdf_limit_value(
                        "cleaned text bytes",
                        cleaned_bytes as u128,
                        limits.max_text_bytes as u128,
                    ));
                }
            }

            if !cleaned.is_empty()
                && !visit(PageContent {
                    page_number: page_idx + 1,
                    text: cleaned,
                })?
            {
                break;
            }
        }

        Ok(())
    }

    fn is_garbage_text(text: &str) -> bool {
        let trimmed = text.trim();
        if trimmed.is_empty() {
            return false;
        }

        let total = trimmed.chars().count();
        if total == 0 {
            return false;
        }

        let garbage_count = trimmed
            .chars()
            .filter(|c| {
                let cp = *c as u32;
                *c == '\u{FFFD}'
                    || (0xE000..=0xF8FF).contains(&cp)
                    || (c.is_control() && *c != '\n' && *c != '\t' && *c != '\r')
            })
            .count();

        let garbage_ratio = garbage_count as f64 / total as f64;

        let readable_count = trimmed
            .chars()
            .filter(|c| c.is_alphanumeric() || c.is_ascii_punctuation() || c.is_ascii_whitespace())
            .count();

        let readable_ratio = readable_count as f64 / total as f64;

        garbage_ratio > 0.15 || readable_ratio < 0.30
    }

    pub fn clean_text(&self, raw: &str) -> String {
        let mut text = String::with_capacity(raw.len());
        for c in raw.nfc() {
            if c.is_control() && c != '\n' && c != '\t' && c != '\r' {
                continue;
            }
            match c {
                '\u{FB00}' => text.push_str("ff"),
                '\u{FB01}' => text.push_str("fi"),
                '\u{FB02}' => text.push_str("fl"),
                '\u{FB03}' => text.push_str("ffi"),
                '\u{FB04}' => text.push_str("ffl"),
                '\u{FB05}' | '\u{FB06}' => text.push_str("st"),
                _ => text.push(c),
            }
        }

        if self.config.dehyphenate {
            let mut joined = String::new();
            let mut cursor = 0;
            for matched in DEHYPHEN.find_iter(&text) {
                let alphabetic = |c: char| c.is_alphabetic() && !c.is_numeric();
                if text[..matched.start()]
                    .chars()
                    .next_back()
                    .is_some_and(alphabetic)
                    && text[matched.end()..].chars().next().is_some_and(alphabetic)
                {
                    if cursor == 0 {
                        joined.reserve(text.len());
                    }
                    joined.push_str(&text[cursor..matched.start()]);
                    cursor = matched.end();
                }
            }
            if cursor != 0 {
                joined.push_str(&text[cursor..]);
                text = joined;
            }
        }

        text = text.nfc().collect();

        text = text.replace('\t', " ").replace("\r\n", "\n");

        if let Cow::Owned(replaced) = SPACES.replace_all(&text, " ") {
            text = replaced;
        }
        if let Cow::Owned(replaced) = NEWLINES.replace_all(&text, "\n\n") {
            text = replaced;
        }

        if self.config.remove_page_numbers {
            let lines: Vec<_> = text.lines().collect();
            let first = lines.iter().position(|line| !line.trim().is_empty());
            let last = lines.iter().rposition(|line| !line.trim().is_empty());
            text = lines
                .into_iter()
                .enumerate()
                .filter(|(i, line)| {
                    (Some(*i) != first && Some(*i) != last) || !PAGE_NUMBER.is_match(line)
                })
                .map(|(_, line)| line)
                .collect::<Vec<_>>()
                .join("\n");
        }

        text.trim().to_string()
    }

    fn chunks_to_training_examples(
        &self,
        chunks: Vec<String>,
        source_file: &str,
    ) -> Vec<TrainingExample> {
        let mut examples = Vec::new();
        #[cfg(test)]
        document_lifetime_tests::observe_training_page();
        let total_chunks = chunks.len();

        for (i, chunk) in chunks.into_iter().enumerate() {
            let metadata = if self.config.include_metadata {
                Some(serde_json::json!({
                    "chunk_index": i,
                    "total_chunks": total_chunks,
                    "source_file": source_file,
                }))
            } else {
                None
            };

            examples.push(TrainingExample {
                input: chunk.clone(),
                output: ResponseFormat::Text(chunk),
                weight: self.config.default_weight,
                metadata,
            });
        }

        examples
    }

    #[cfg(test)]
    fn split_text_into_chunks(&self, text: &str) -> Vec<String> {
        self.split_text_into_chunks_with_budget(text, &mut ChunkBudget::new(None))
            .unwrap()
    }

    fn split_text_into_chunks_with_budget(
        &self,
        text: &str,
        budget: &mut ChunkBudget,
    ) -> Result<Vec<String>, PdfError> {
        if self.config.validate().is_err() || text.trim().is_empty() {
            return Ok(Vec::new());
        }
        let text = text.trim();
        if text.chars().count() <= self.config.max_chunk_size {
            return Ok(vec![budget.take(text)?]);
        }
        let segments = if self.config.split_by_paragraph {
            self.split_into_paragraph_segments(text)
        } else if self.config.split_by_sentence {
            self.split_into_sentences(text)
        } else {
            vec![text.to_owned()]
        };
        let mut chars = Vec::new();
        let mut boundaries = std::collections::BTreeSet::new();
        for segment in segments {
            chars.extend(segment.chars());
            boundaries.insert(chars.len());
        }
        let mut chunks = Vec::new();
        let mut start = 0usize;
        let mut trimmed = TrimmedWindow::default();
        while start < chars.len() {
            let hard_end = start
                .saturating_add(self.config.max_chunk_size)
                .min(chars.len());
            let end = if hard_end == chars.len() {
                hard_end
            } else {
                let minimum = self
                    .config
                    .min_chunk_size
                    .max(self.config.chunk_overlap + 1);
                let earliest = start.saturating_add(minimum).min(hard_end);
                boundaries
                    .range(earliest..=hard_end)
                    .next_back()
                    .copied()
                    .unwrap_or(hard_end)
            };
            let chunk = trimmed.get(&chars, start, end);
            if !chunk.is_empty() {
                chunks.push(budget.take_chars(chunk)?);
            }
            if end == chars.len() {
                break;
            }

            start = end - self.config.chunk_overlap;
        }
        Ok(chunks)
    }

    fn split_into_paragraph_segments(&self, text: &str) -> Vec<String> {
        let mut segments = Vec::new();

        for para in text.split_inclusive("\n\n") {
            if para.chars().count() <= self.config.max_chunk_size {
                segments.push(para.to_owned());
            } else if self.config.split_by_sentence {
                let sentences = self.split_into_sentences(para);
                segments.extend(sentences);
            } else {
                segments.push(para.to_owned());
            }
        }

        segments
    }

    fn split_into_sentences(&self, text: &str) -> Vec<String> {
        let abbreviations = [
            "Dr", "Mr", "Mrs", "Ms", "Prof", "Inc", "Ltd", "Co", "Jr", "Sr", "St", "etc", "vs",
            "ca", "Nr", "Abs", "bzw", "vgl", "sog", "Fig", "Tab", "Vol", "No", "Dept", "Gen",
            "Gov", "Sgt", "Cpl", "Pvt", "Capt", "Col", "Maj", "Rev", "Jan", "Feb", "Mar", "Apr",
            "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec", "Mon", "Tue", "Wed", "Thu", "Fri",
            "Sat", "Sun",
        ];

        let mut sentences = Vec::new();
        let mut current = String::new();
        let mut parenthesis_balance = 0isize;
        let chars: Vec<char> = text.chars().collect();
        let len = chars.len();
        let mut i = 0;

        while i < len {
            current.push(chars[i]);
            match chars[i] {
                '(' => parenthesis_balance += 1,
                ')' => parenthesis_balance -= 1,
                _ => {}
            }

            if chars[i] == '.' || chars[i] == '!' || chars[i] == '?' {
                if chars[i] == '.' && i + 2 < len && chars[i + 1] == '.' && chars[i + 2] == '.' {
                    current.push(chars[i + 1]);
                    current.push(chars[i + 2]);
                    i += 3;
                    continue;
                }

                if parenthesis_balance > 0 {
                    i += 1;
                    continue;
                }

                if chars[i] == '.' {
                    let has_digit_before = i > 0 && chars[i - 1].is_ascii_digit();
                    let has_digit_after = i + 1 < len && chars[i + 1].is_ascii_digit();
                    if has_digit_before && has_digit_after {
                        i += 1;
                        continue;
                    }
                }

                if chars[i] == '.' {
                    let word_before = extract_word_before(&chars, i);
                    if abbreviations.iter().any(|a| *a == word_before) {
                        i += 1;
                        continue;
                    }

                    if !word_before.is_empty()
                        && word_before.chars().count() <= 2
                        && i + 1 < len
                        && chars[i + 1].is_alphabetic()
                    {
                        i += 1;
                        continue;
                    }
                }

                let next_pos = skip_whitespace(&chars, i + 1);
                if next_pos >= len || chars[next_pos].is_uppercase() || chars[next_pos] == '\n' {
                    sentences.push(std::mem::take(&mut current));
                    parenthesis_balance = 0;
                }
            }

            i += 1;
        }

        if !current.is_empty() {
            sentences.push(current);
        }

        sentences
    }

    pub fn save_knowledge_base<P: AsRef<Path>>(
        &self,
        kb: &KnowledgeBase,
        path: P,
    ) -> Result<(), PdfError> {
        kb.save(Some(PathBuf::from(path.as_ref())))
            .map_err(|e| PdfError::IoError(std::io::Error::other(e.to_string())))
    }

    pub fn save_knowledge_base_if_absent<P: AsRef<Path>>(
        &self,
        kb: &KnowledgeBase,
        path: P,
    ) -> Result<(), PdfError> {
        for example in kb.get_examples() {
            example
                .validate()
                .map_err(|e| PdfError::PdfError(e.to_string()))?;
        }
        crate::persistence::atomic_write_pretty(
            path.as_ref(),
            false,
            kb.get_examples(),
            None,
            |error| PdfError::PdfError(error.to_string()),
        )
    }
}

fn extract_word_before(chars: &[char], pos: usize) -> String {
    if pos == 0 {
        return String::new();
    }
    let mut end = pos;

    end = end.saturating_sub(1);

    let mut word = String::new();
    let mut j = end;
    loop {
        if chars[j].is_alphabetic() {
            word.push(chars[j]);
        } else {
            break;
        }
        if j == 0 {
            break;
        }
        j -= 1;
    }
    word.chars().rev().collect()
}

fn skip_whitespace(chars: &[char], pos: usize) -> usize {
    let mut p = pos;
    while p < chars.len() && (chars[p] == ' ' || chars[p] == '\t') {
        p += 1;
    }
    p
}

pub fn pdf_to_knowledge_base<P: AsRef<Path>>(path: P) -> Result<KnowledgeBase, PdfError> {
    PdfLoader::new().pdf_to_knowledge_base(path)
}

pub fn pdf_to_training_examples<P: AsRef<Path>>(path: P) -> Result<Vec<TrainingExample>, PdfError> {
    PdfLoader::new().pdf_to_training_examples(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cleaning_expands_all_latin_presentation_ligatures() {
        let loader = PdfLoader::new();
        assert_eq!(loader.clean_text("ﬀ ﬁ ﬂ ﬃ ﬄ ﬅ ﬆ"), "ff fi fl ffi ffl st st");
        assert_eq!(loader.clean_text("firﬅ coﬆ"), "first cost");
    }

    #[test]
    fn combined_cleaning_preserves_composition_order_and_numeric_boundaries() {
        let loader = PdfLoader::with_config(PdfLoaderConfig {
            remove_page_numbers: false,
            ..Default::default()
        });
        let input = "A\0\u{301} ﬆ \u{1100}-\n\u{1161}\tText\r\n10-\n20";
        let expected = "Á st 가 Text\n10-\n20";
        assert_eq!(loader.clean_text(input), expected);
        assert_eq!(loader.clean_text(expected), expected);
    }

    #[test]
    fn latin_ligature_cleaning_does_not_apply_general_compatibility_folding() {
        let loader = PdfLoader::new();
        assert_eq!(loader.clean_text("① Ⅳ ℌ ﬓ ﬆ"), "① Ⅳ ℌ ﬓ st");
        let input = "42\nﬀ ﬁ ﬂ ﬃ ﬄ ﬅ ﬆ\n43";
        for numbers in [false, true] {
            let loader = PdfLoader::with_config(PdfLoaderConfig {
                remove_page_numbers: numbers,
                ..Default::default()
            });
            let text = loader.clean_text(input);
            assert!(text.contains("ff fi fl ffi ffl st st"));
            assert_eq!(text.contains("42"), !numbers);
            assert_eq!(text.contains("43"), !numbers);
        }
    }

    #[test]
    fn monotonic_trim_windows_match_unicode_string_trimming() {
        let alphabet = [
            'A', 'ä', '😀', '尾', ' ', '\t', '\r', '\n', '\u{85}', '\u{a0}', '\u{2003}',
            '\u{3000}', '\u{200b}',
        ];
        let mut state = 0x0390_2026_1120u64;
        for _ in 0..2048 {
            let mut chars = Vec::new();
            for _ in 0..128 {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                chars.push(alphabet[state as usize % alphabet.len()]);
            }
            let mut trimmed = TrimmedWindow::default();
            let mut start = 0;
            let mut end = 17;
            while start < chars.len() {
                let expected: String = chars[start..end].iter().collect();
                let actual: String = trimmed.get(&chars, start, end).iter().collect();
                assert_eq!(actual, expected.trim());
                start += 1 + state as usize % 7;
                end = (end + 1 + (state >> 8) as usize % 7)
                    .max(start)
                    .min(chars.len());
            }
        }
    }

    #[test]
    fn whitespace_heavy_overlap_preserves_budgeted_output() {
        let text = format!("A{}B", " \u{2003}\t\r\n".repeat(20000));
        let loader = PdfLoader::with_config(PdfLoaderConfig {
            min_chunk_size: 1,
            max_chunk_size: 1000,
            chunk_overlap: 999,
            split_by_paragraph: false,
            split_by_sentence: false,
            ..Default::default()
        });
        let mut exact = ChunkBudget::new(Some(PdfImportLimits::new(1024, 1, 2, 2).unwrap()));
        assert_eq!(
            loader
                .split_text_into_chunks_with_budget(&text, &mut exact)
                .unwrap(),
            ["A", "B"]
        );
        let mut limited = ChunkBudget::new(Some(PdfImportLimits::new(1024, 1, 2, 1).unwrap()));
        assert!(loader
            .split_text_into_chunks_with_budget(&text, &mut limited)
            .unwrap_err()
            .to_string()
            .contains("chunk count"));
    }

    #[test]
    fn char_budgets_match_string_budgets_without_consuming_failed_reservations() {
        for bytes in [1, 8, 9, 20] {
            let limits = PdfImportLimits::new(1024, 1, bytes, 2).unwrap();
            let mut strings = ChunkBudget::new(Some(limits));
            let mut chars = ChunkBudget::new(Some(limits));
            for text in ["ä😀尾", "A", "B"] {
                let a = strings.take(text).map_err(|e| e.to_string());
                let b = chars
                    .take_chars(&text.chars().collect::<Vec<_>>())
                    .map_err(|e| e.to_string());
                assert_eq!(a, b);
                assert_eq!((strings.chunks, strings.bytes), (chars.chunks, chars.bytes));
            }
        }
    }

    #[test]
    fn sentence_and_paragraph_segmentation_preserves_source_text() {
        let text = "Start.\nNext!\t  More?\r\nLast.\n\n\n    Code();\n\tTail.";
        let loader = PdfLoader::with_config(PdfLoaderConfig {
            max_chunk_size: 20,
            chunk_overlap: 0,
            min_chunk_size: 1,
            ..Default::default()
        });
        assert_eq!(loader.split_into_sentences(text).concat(), text);
        assert_eq!(loader.split_into_paragraph_segments(text).concat(), text);
    }

    #[test]
    fn every_chunk_is_a_contiguous_excerpt_of_the_cleaned_page() {
        let text = "Start.\nNext!\t  More?\r\nLast.\n\n\n    Code();\n\tTail. More content. End.";
        for paragraphs in [false, true] {
            for sentences in [false, true] {
                for overlap in [0, 4, 19] {
                    let loader = PdfLoader::with_config(PdfLoaderConfig {
                        max_chunk_size: 20,
                        chunk_overlap: overlap,
                        min_chunk_size: 1,
                        split_by_paragraph: paragraphs,
                        split_by_sentence: sentences,
                        ..Default::default()
                    });
                    let chunks = loader.split_text_into_chunks(text);
                    assert!(!chunks.is_empty());
                    for chunk in &chunks {
                        assert!(text.contains(chunk), "fabricated excerpt: {chunk:?}");
                        assert!(chunk.chars().count() <= 20);
                    }
                }
            }
        }
    }

    #[test]
    fn generated_chunk_cases_preserve_content_and_character_limits() {
        let pieces = [
            "Alpha.",
            "\n",
            "\n\n",
            "\t  ",
            "\r\n",
            " Ä😀尾 ",
            "Dr. Name ",
            "3.14!",
            " (x.) ",
            "Lower?",
            "    code();",
        ];
        let mut state = 0x0202_6112_0038u64;
        for case in 0..2048 {
            let mut text = format!("Case{case}: ");
            for _ in 0..20 {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                text.push_str(pieces[state as usize % pieces.len()]);
            }
            text.push_str(" END尾");
            let maximum = 5 + state as usize % 76;
            for paragraphs in [false, true] {
                for sentences in [false, true] {
                    for overlap in [0, maximum / 2, maximum - 1] {
                        let loader = PdfLoader::with_config(PdfLoaderConfig {
                            min_chunk_size: 1,
                            max_chunk_size: maximum,
                            chunk_overlap: overlap,
                            split_by_paragraph: paragraphs,
                            split_by_sentence: sentences,
                            ..Default::default()
                        });
                        assert_eq!(loader.split_into_sentences(&text).concat(), text);
                        assert_eq!(loader.split_into_paragraph_segments(&text).concat(), text);
                        let chunks = loader.split_text_into_chunks(&text);
                        assert!(chunks.len() <= text.chars().count());
                        assert!(chunks.iter().all(|chunk| !chunk.is_empty()
                            && chunk.chars().count() <= maximum
                            && text.contains(chunk)));
                        if overlap == 0 {
                            let original: String =
                                text.chars().filter(|c| !c.is_whitespace()).collect();
                            let joined: String = chunks
                                .concat()
                                .chars()
                                .filter(|c| !c.is_whitespace())
                                .collect();
                            assert_eq!(joined, original);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn unexpected_parser_unwind_remains_an_import_error() {
        let result = checked_pdf_call("a future parser failure", || -> Result<(), &str> {
            panic!("injected parser unwind");
        });
        assert!(
            matches!(result, Err(PdfError::PdfError(message)) if message.contains("panicked") && message.contains("no import result"))
        );
    }

    #[test]
    fn chunk_limits_count_utf8_bytes_instead_of_unicode_scalars() {
        let text = "ä😀尾";
        let mut too_small = ChunkBudget::new(Some(
            PdfImportLimits::new(1024, 1, text.len() - 1, 1).unwrap(),
        ));
        assert!(too_small.take(text).is_err());
        let mut exact =
            ChunkBudget::new(Some(PdfImportLimits::new(1024, 1, text.len(), 1).unwrap()));
        assert_eq!(exact.take(text).unwrap(), text);
    }

    #[test]
    fn punctuation_dense_parenthesized_text_preserves_all_content() {
        let text = format!("({}) End.", "x.".repeat(100000));
        assert_eq!(PdfLoader::new().split_into_sentences(&text), vec![text]);
    }

    #[test]
    fn long_unicode_segments_are_bounded_and_keep_the_tail() {
        for overlap in [0, 5, 19] {
            let loader = PdfLoader::with_config(PdfLoaderConfig {
                min_chunk_size: 10,
                max_chunk_size: 20,
                chunk_overlap: overlap,
                split_by_paragraph: false,
                split_by_sentence: false,
                ..Default::default()
            });
            let input = format!("{}尾", "ä😀".repeat(45));
            let chunks = loader.split_text_into_chunks(&input);
            assert!(chunks.iter().all(|chunk| chunk.chars().count() <= 20));
            assert!(chunks.last().unwrap().ends_with('尾'));
            let mut reconstructed = chunks[0].clone();
            for chunk in chunks.iter().skip(1) {
                reconstructed.extend(chunk.chars().skip(overlap));
            }
            assert_eq!(reconstructed, input);
        }
    }

    #[test]
    fn test_clean_text_ligatures() {
        let loader = PdfLoader::new();
        let input = "e\u{FB03}cient and e\u{FB00}ective o\u{FB04}ine";
        let result = loader.clean_text(input);
        assert!(result.contains("efficient"));
        assert!(result.contains("effective"));
        assert!(result.contains("offline"));
    }

    #[test]
    fn test_clean_text_dehyphenation() {
        let loader = PdfLoader::new();
        let input = "This is incor-\nporated into the system.";
        let result = loader.clean_text(input);
        assert!(result.contains("incorporated"));
        assert!(!result.contains("incor-"));
    }

    #[test]
    fn dehyphenation_preserves_numeric_ranges_and_paragraph_boundaries() {
        let loader = PdfLoader::with_config(PdfLoaderConfig {
            remove_page_numbers: false,
            ..Default::default()
        });
        for input in [
            "Range 10-\n20 units.",
            "Range Ⅳ-\nⅤ units.",
            "Keep x_-\nname unchanged.",
            "End-\n\nStart of another paragraph.",
            "End-\n \t\nStart of another paragraph.",
        ] {
            let result = loader.clean_text(input);
            assert!(result.contains("-\n"), "{input:?} became {result:?}");
        }
    }

    #[test]
    fn dehyphenation_handles_chained_splits_and_unicode_composition() {
        let loader = PdfLoader::new();
        for (input, expected) in [
            ("com-\np-\nuter", "computer"),
            ("infor-\r\nma-\r\ntion", "information"),
            ("κα-\nλη-\nμέρα", "καλημέρα"),
            ("\u{1100}-\n\u{1161}", "가"),
            ("A\0\u{301}", "Á"),
        ] {
            let result = loader.clean_text(input);
            assert_eq!(result, expected);
            assert_eq!(loader.clean_text(&result), result);
        }
    }

    #[test]
    fn dehyphenation_long_chains_keep_all_letters_and_can_be_disabled() {
        let input = format!("{}z", "a-\n".repeat(20000));
        let expected = format!("{}z", "a".repeat(20000));
        assert_eq!(PdfLoader::new().clean_text(&input), expected);
        let loader = PdfLoader::with_config(PdfLoaderConfig {
            dehyphenate: false,
            ..Default::default()
        });
        assert_eq!(loader.clean_text(&input), input);
    }

    #[test]
    fn test_clean_text_whitespace() {
        let loader = PdfLoader::new();
        let input = "Hello   world.\t\tTest.\r\nLine.\n\n\n\n\nParagraph.";
        let result = loader.clean_text(input);
        assert!(result.contains("Hello world."));
        assert!(!result.contains("   "));
        assert!(!result.contains("\t"));
        assert!(!result.contains("\r"));

        assert!(!result.contains("\n\n\n"));
    }

    #[test]
    fn cleaned_pages_and_chunked_examples_preserve_whitespace_boundaries() {
        let loader = PdfLoader::with_config(PdfLoaderConfig {
            min_chunk_size: 1,
            max_chunk_size: 6,
            chunk_overlap: 2,
            ..Default::default()
        });
        for (input, expected) in [
            ("Plain text.", "Plain text."),
            ("One   two.", "One two."),
            ("One\n\n\ntwo.", "One\n\ntwo."),
            (
                "42\r\nA\u{301}  ﬁ\tco-\noperate\r\n\n\nEnd\r\n43",
                "Á fi cooperate\n\nEnd",
            ),
        ] {
            let cleaned = loader.clean_text(input);
            assert_eq!(cleaned.as_bytes(), expected.as_bytes());
            let examples = |text| {
                let chunks = loader.split_text_into_chunks(text);
                serde_json::to_vec(&loader.chunks_to_training_examples(chunks, "source.pdf"))
                    .unwrap()
            };
            assert_eq!(examples(&cleaned), examples(expected));
        }
    }

    #[test]
    fn test_clean_text_page_numbers() {
        let loader = PdfLoader::new();
        let input = "42\nSome text here.\nMore text.\nEnd.\n- 7 -";
        let result = loader.clean_text(input);
        assert!(!result.contains("\n42\n"));
        assert!(!result.contains("- 7 -"));
        assert!(result.contains("Some text here."));
        assert!(result.contains("More text."));
    }

    #[test]
    fn page_number_removal_keeps_internal_numeric_data_and_can_be_disabled() {
        let input = "\n42\nMeasurements\n100\n200\nEnd of table\n- 43 -\n";
        let result = PdfLoader::new().clean_text(input);
        assert_eq!(result, "Measurements\n100\n200\nEnd of table");
        let loader = PdfLoader::with_config(PdfLoaderConfig {
            remove_page_numbers: false,
            ..Default::default()
        });
        assert_eq!(loader.clean_text(input), input.trim());
    }

    #[test]
    fn test_clean_text_control_chars() {
        let loader = PdfLoader::new();
        let input = "Hello\x00\x01\x02 World\x0B\x0C test\nnewline";
        let result = loader.clean_text(input);
        assert!(result.contains("Hello World test"));
        assert!(result.contains("newline"));
    }

    #[test]
    fn test_improved_sentence_split() {
        let loader = PdfLoader::new();

        let text = "Dr. Smith went to Washington. He met Prof. Jones there.";
        let sentences = loader.split_into_sentences(text);

        assert!(
            sentences.len() == 2,
            "Expected 2 sentences, got {}: {:?}",
            sentences.len(),
            sentences
        );

        let text2 = "The value is 3.14 approximately. That is correct.";
        let sentences2 = loader.split_into_sentences(text2);
        assert!(
            sentences2.len() == 2,
            "Expected 2 sentences, got {}: {:?}",
            sentences2.len(),
            sentences2
        );

        let text3 = "Wait... What happened? Nothing.";
        let sentences3 = loader.split_into_sentences(text3);
        assert!(
            sentences3.len() <= 3,
            "Ellipsis caused too many splits: {:?}",
            sentences3
        );
    }

    #[test]
    fn test_paragraph_chunking() {
        let config = PdfLoaderConfig {
            min_chunk_size: 10,
            max_chunk_size: 200,
            chunk_overlap: 0,
            split_by_paragraph: true,
            split_by_sentence: true,
            clean_text: false,
            ..Default::default()
        };
        let loader = PdfLoader::with_config(config);

        let text = "First paragraph with some text.\n\nSecond paragraph with more text.\n\nThird paragraph here.";
        let chunks = loader.split_text_into_chunks(text);

        assert!(!chunks.is_empty(), "Should produce at least one chunk");
    }

    #[test]
    fn test_split_into_sentences_basic() {
        let loader = PdfLoader::new();
        let text = "This is a sentence. This is a second sentence! Is this a third sentence?";
        let sentences = loader.split_into_sentences(text);
        assert_eq!(sentences.len(), 3);
    }

    #[test]
    fn test_split_text_into_chunks() {
        let config = PdfLoaderConfig {
            min_chunk_size: 5,
            max_chunk_size: 20,
            chunk_overlap: 5,
            split_by_paragraph: false,
            ..Default::default()
        };
        let loader = PdfLoader::with_config(config);

        let text = "This is a test. This is another test.";
        let chunks = loader.split_text_into_chunks(text);

        assert!(chunks.len() >= 2);

        for chunk in &chunks {
            assert!(chunk.chars().count() <= 20);
        }
    }

    #[test]
    fn test_no_clean_config() {
        let config = PdfLoaderConfig {
            clean_text: false,
            dehyphenate: false,
            remove_page_numbers: false,
            ..Default::default()
        };
        let loader = PdfLoader::with_config(config);

        let raw = "incor-\nporated";

        let result = loader.clean_text(raw);
        assert!(
            result.contains("incor-"),
            "Dehyphenation should be disabled"
        );
    }

    #[test]
    fn test_garbage_detection_binary() {
        let garbage = "v>It\u{FFFD}<\u{FFFD}o\u{FFFD}\u{FFFD}\u{FFFD}.\u{FFFD}\u{FFFD};d\u{FFFD}a\u{FFFD}P\u{FFFD}1\u{FFFD}W<\u{FFFD}\u{FFFD}\u{FFFD}R";
        assert!(
            PdfLoader::is_garbage_text(garbage),
            "Should detect binary garbage"
        );
    }

    #[test]
    fn test_garbage_detection_clean_text() {
        let clean =
            "This is a perfectly normal English sentence. It has proper words and punctuation.";
        assert!(
            !PdfLoader::is_garbage_text(clean),
            "Should NOT flag clean text as garbage"
        );
    }

    #[test]
    fn test_garbage_detection_private_use_area() {
        let pua: String = (0..50)
            .map(|i| char::from_u32(0xE000 + i).unwrap())
            .collect();
        assert!(
            PdfLoader::is_garbage_text(&pua),
            "Should detect PUA-heavy text as garbage"
        );
    }

    #[test]
    fn test_garbage_detection_mixed() {
        let mostly_ok = "Hello world. Some text here with a \u{FFFD} or two.";
        assert!(
            !PdfLoader::is_garbage_text(mostly_ok),
            "Small amount of replacement chars is OK"
        );
    }
}

#[cfg(test)]
mod document_lifetime_tests {
    use super::*;
    use std::cell::RefCell;
    use std::rc::{Rc, Weak};

    #[derive(Default)]
    struct Observations {
        parser: Weak<pdf_oxide::PdfDocument>,
        opens: usize,
        training_pages: usize,
    }

    thread_local! {
        static OBSERVATIONS: RefCell<Option<Observations>> = const { RefCell::new(None) };
    }

    pub(super) fn observe_open(parser: pdf_oxide::PdfDocument) -> Rc<pdf_oxide::PdfDocument> {
        let parser = Rc::new(parser);
        OBSERVATIONS.with_borrow_mut(|state| {
            if let Some(state) = state {
                state.parser = Rc::downgrade(&parser);
                state.opens += 1;
            }
        });
        parser
    }

    pub(super) fn observe_training_page() {
        OBSERVATIONS.with_borrow_mut(|state| {
            if let Some(state) = state {
                assert_eq!(
                    state.parser.strong_count(),
                    0,
                    "PDF parser still live during training example construction"
                );
                state.training_pages += 1;
            }
        });
    }

    fn check_conversion(convert: impl FnOnce(&PdfLoader, &Path) -> usize) {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/pdf/count-subtrees-correct.pdf");
        let loader = PdfLoader::with_config(PdfLoaderConfig {
            min_chunk_size: 1,
            ..Default::default()
        })
        .with_limits(PdfImportLimits::default());

        OBSERVATIONS.set(Some(Observations::default()));
        let example_count = convert(&loader, &path);
        let state = OBSERVATIONS.take().unwrap();
        assert_eq!(state.opens, 1);
        assert_eq!(state.training_pages, 3);
        assert_eq!(example_count, 3);
    }

    #[test]
    fn parser_is_released_before_training_examples() {
        check_conversion(|loader, path| loader.pdf_to_training_examples(path).unwrap().len());
    }

    #[test]
    fn preview_releases_parser_before_training_examples() {
        check_conversion(|loader, path| {
            loader
                .pdf_to_knowledge_base_with_preview(path, 2, |pages| {
                    assert_eq!(pages.len(), 2);
                    OBSERVATIONS.with_borrow(|state| {
                        assert_eq!(state.as_ref().unwrap().parser.strong_count(), 1);
                    });
                })
                .unwrap()
                .get_examples()
                .len()
        });
    }
}
