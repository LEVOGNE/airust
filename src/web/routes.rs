use crate::agent::ResponseFormat;
use crate::knowledge::KnowledgeBase;
use crate::pdf_loader::PdfLoader;
use crate::web::state::SharedState;
use axum::extract::{Multipart, Path, Query, State};
use axum::http::StatusCode;
use axum::response::Html;
use axum::Json;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

struct FieldLimit;

impl FieldLimit {
    const NAME: usize = 256;
    const COLOR: usize = 64;
    const TEXT: usize = 4096;
    const METADATA: usize = 64 * 1024;
    const CONTENT: usize = 1024 * 1024;
    const SETTINGS: usize = 256;
    const TATOEBA_ROWS: usize = 200_000;
    const KNOWLEDGE_FILE: usize = 64 * 1024 * 1024;

    fn check(field: &str, value: &str, max_bytes: usize) -> Result<(), (StatusCode, String)> {
        if value.len() > max_bytes {
            return Err((
                StatusCode::PAYLOAD_TOO_LARGE,
                format!("{field} exceeds {max_bytes} bytes"),
            ));
        }
        Ok(())
    }

    fn count(field: &str, count: usize, max: usize) -> Result<(), (StatusCode, String)> {
        if count > max {
            return Err((
                StatusCode::PAYLOAD_TOO_LARGE,
                format!("{field} exceeds {max} entries"),
            ));
        }
        Ok(())
    }
}

pub async fn index() -> Html<String> {
    Html(include_str!("static/index.html").replace("{{AIRUST_VERSION}}", crate::VERSION))
}

pub struct StaticAsset;

impl StaticAsset {
    const FILES: [(&'static str, &'static str, &'static [u8]); 6] = [
        (
            "/manifest.webmanifest",
            "application/manifest+json",
            include_bytes!("static/manifest.webmanifest"),
        ),
        ("/vt323.ttf", "font/ttf", include_bytes!("static/vt323.ttf")),
        (
            "/app.js",
            "text/javascript; charset=utf-8",
            include_bytes!("static/app.js"),
        ),
        (
            "/styles.css",
            "text/css; charset=utf-8",
            include_bytes!("static/styles.css"),
        ),
        ("/logo.png", "image/png", include_bytes!("static/logo.png")),
        (
            "/favicon.png",
            "image/png",
            include_bytes!("static/favicon.png"),
        ),
    ];

    pub async fn serve(uri: axum::http::Uri) -> axum::response::Response {
        use axum::response::IntoResponse;
        let path = uri.path();
        if let Some((_, kind, bytes)) = Self::FILES.iter().find(|(name, _, _)| *name == path) {
            return ([(axum::http::header::CONTENT_TYPE, *kind)], *bytes).into_response();
        }
        if path.starts_with("/api/") || path.contains('.') {
            return StatusCode::NOT_FOUND.into_response();
        }
        index().await.into_response()
    }
}

#[derive(Serialize)]
pub struct StatusResponse {
    agent: String,
    active_agents: Vec<String>,
    examples: usize,
    version: String,
}

pub async fn status(State(state): State<SharedState>) -> Json<StatusResponse> {
    let s = state.read().await;
    Json(StatusResponse {
        agent: s.active_agents_display(),
        active_agents: s.active_agents.clone(),
        examples: s.knowledge_base.get_examples().len(),
        version: crate::VERSION.to_string(),
    })
}

#[derive(Deserialize)]
pub struct QueryRequest {
    input: String,
    #[serde(default)]
    add_context: bool,
    #[serde(default)]
    chat_id: Option<i64>,
}

#[derive(Serialize)]
pub struct SettingsChange {
    key: String,
    value: String,
}

#[derive(Serialize)]
pub struct QueryResponse {
    response: String,
    confidence: f32,
    agent: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    agents_used: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    settings_changed: Option<Vec<SettingsChange>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    metadata: Option<serde_json::Value>,
}

struct SettingsCommand {
    changes: Vec<(String, String)>,
    description: String,
}

fn detect_settings_command(
    input: &str,
    current_theme: impl FnOnce() -> Option<String>,
) -> Option<SettingsCommand> {
    let lower = input.strip_prefix("/settings ")?.to_ascii_lowercase();
    let mut changes = Vec::new();
    let mut descriptions = Vec::new();
    if lower.split_whitespace().any(|word| word == "dark") {
        changes.push(("theme".to_owned(), "dark".to_owned()));
        descriptions.push("Dark theme");
    } else if lower.split_whitespace().any(|word| word == "light") {
        changes.push(("theme".to_owned(), "light".to_owned()));
        descriptions.push("Light theme");
    }
    let theme = if current_theme().as_deref() == Some("light") {
        "light"
    } else {
        "dark"
    };
    for (name, hex) in [
        ("green", "#44d7a8"),
        ("red", "#e05566"),
        ("blue", "#4488ee"),
        ("purple", "#7c6ef0"),
        ("orange", "#e08844"),
        ("pink", "#e055aa"),
        ("yellow", "#e0c844"),
        ("cyan", "#44c8d7"),
        ("black", "#0a0a0a"),
        ("white", "#f5f5f5"),
    ] {
        if lower.split_whitespace().any(|word| word == name) {
            if lower.split_whitespace().any(|word| word == "background") {
                changes.push((format!("{theme}.bg_color"), hex.to_owned()));
                changes.push((format!("{theme}.bg_auto"), "false".to_owned()));
            } else {
                changes.push((format!("{theme}.accent_color"), hex.to_owned()));
            }
            descriptions.push(name);
            break;
        }
    }
    if changes.is_empty() {
        None
    } else {
        Some(SettingsCommand {
            changes,
            description: format!("Settings updated: {}", descriptions.join(", ")),
        })
    }
}

pub async fn query(
    State(state): State<SharedState>,
    Json(req): Json<QueryRequest>,
) -> Result<Json<QueryResponse>, (StatusCode, String)> {
    if req.input.trim().is_empty() || req.input.len() > 4096 {
        return Err((
            StatusCode::BAD_REQUEST,
            "Query must contain 1 to 4096 bytes".to_owned(),
        ));
    }
    let mut s = state.write().await;

    let settings_cmd =
        detect_settings_command(&req.input, || s.db.get_setting("theme").ok().flatten());

    if let Some(ref cmd) = settings_cmd {
        s.db.set_settings(
            cmd.changes
                .iter()
                .map(|(key, value)| (key.as_str(), value.as_str())),
        )
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    }

    let (response_str, confidence, agent_name, agents_used, metadata) =
        if let Some(ref cmd) = settings_cmd {
            (
                cmd.description.clone(),
                1.0_f32,
                s.active_agents_display(),
                None,
                None,
            )
        } else {
            let (result, winning_agent) = s.query_best(&req.input);
            let resp = if req.add_context {
                let text = result.response.to_string();
                s.add_context_to_agents(req.input.clone(), result.response);
                text
            } else {
                result.response.into()
            };
            let conf = result.confidence;
            let used: Vec<String> = s.active_agents.clone();
            (resp, conf, winning_agent, Some(used), result.metadata)
        };

    if let Some(chat_id) = req.chat_id {
        let _ =
            s.db.add_chat_pair(chat_id, &req.input, &response_str, f64::from(confidence));
    }

    let sc = settings_cmd.map(|cmd| {
        cmd.changes
            .into_iter()
            .map(|(key, value)| SettingsChange { key, value })
            .collect()
    });

    Ok(Json(QueryResponse {
        response: response_str,
        confidence,
        agent: agent_name,
        agents_used,
        settings_changed: sc,
        metadata,
    }))
}

#[derive(Deserialize)]
pub struct SwitchRequest {
    #[serde(default)]
    agent_type: Option<String>,
    #[serde(default)]
    agent_types: Option<Vec<String>>,
}

#[derive(Serialize)]
pub struct SwitchResponse {
    agent: String,
    active_agents: Vec<String>,
    examples: usize,
}

pub async fn switch_agent(
    State(state): State<SharedState>,
    Json(req): Json<SwitchRequest>,
) -> Result<Json<SwitchResponse>, (StatusCode, String)> {
    let mut s = state.write().await;

    let requested: Vec<String> = if let Some(types) = req.agent_types {
        types
    } else if let Some(t) = req.agent_type {
        vec![t]
    } else {
        return Err((
            StatusCode::BAD_REQUEST,
            "No agent type(s) specified".to_string(),
        ));
    };

    let valid_types = ["exact", "fuzzy", "tfidf", "context"];
    for t in &requested {
        if !valid_types.contains(&t.as_str()) {
            return Err((
                StatusCode::BAD_REQUEST,
                format!("Unknown agent type: {}", t),
            ));
        }
    }

    if requested.is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            "At least one agent must be selected".to_string(),
        ));
    }

    s.active_agents = requested;

    Ok(Json(SwitchResponse {
        agent: s.active_agents_display(),
        active_agents: s.active_agents.clone(),
        examples: s.knowledge_base.get_examples().len(),
    }))
}

#[derive(Serialize)]
pub struct KnowledgeEntry {
    index: usize,
    input: String,
    output: String,
    weight: f32,
}

#[derive(Deserialize)]
pub struct KnowledgeQuery {
    #[serde(default)]
    search: Option<String>,
    #[serde(default = "default_kb_offset")]
    offset: usize,
    #[serde(default = "default_kb_limit")]
    limit: usize,
}

fn default_kb_offset() -> usize {
    0
}
fn default_kb_limit() -> usize {
    20
}

#[derive(Serialize)]
pub struct KnowledgeListResponse {
    entries: Vec<KnowledgeEntry>,
    total: usize,
    filtered: usize,
    offset: usize,
    limit: usize,
}

pub async fn list_knowledge(
    State(state): State<SharedState>,
    Query(q): Query<KnowledgeQuery>,
) -> Json<KnowledgeListResponse> {
    let s = state.read().await;
    let all = s.knowledge_base.get_examples();
    let total = all.len();

    let entry = |(index, example): (usize, &crate::agent::TrainingExample)| KnowledgeEntry {
        index,
        input: example.input.clone(),
        output: String::from(example.output.clone()),
        weight: example.weight,
    };
    let (entries, filtered) = if let Some(search) = q.search.as_deref().filter(|s| !s.is_empty()) {
        let lower = search.to_lowercase();
        let mut entries = Vec::new();
        let mut matched = 0;
        for (index, example) in all.iter().enumerate() {
            if example.input.to_lowercase().contains(&lower)
                || example.output.to_string().to_lowercase().contains(&lower)
            {
                if matched >= q.offset && entries.len() < q.limit {
                    entries.push(entry((index, example)));
                }
                matched += 1;
            }
        }
        (entries, matched)
    } else {
        let start = q.offset.min(total);
        let end = start.saturating_add(q.limit).min(total);
        let entries = (start..end).zip(&all[start..end]).map(entry).collect();
        (entries, total)
    };

    Json(KnowledgeListResponse {
        entries,
        total,
        filtered,
        offset: q.offset,
        limit: q.limit,
    })
}

#[derive(Deserialize)]
pub struct AddKnowledgeRequest {
    input: String,
    output: String,
    #[serde(default = "default_weight")]
    weight: f32,
}

fn default_weight() -> f32 {
    1.0
}

#[derive(Serialize)]
pub struct AddKnowledgeResponse {
    examples: usize,
}

pub async fn add_knowledge(
    State(state): State<SharedState>,
    Json(req): Json<AddKnowledgeRequest>,
) -> Result<Json<AddKnowledgeResponse>, (StatusCode, String)> {
    let example = crate::TrainingExample {
        input: req.input,
        output: ResponseFormat::Text(req.output),
        weight: req.weight,
        metadata: None,
    };
    validate_web_example(&example)?;
    let mut s = state.write().await;
    s.store_example(None, example)
        .map_err(|error| (StatusCode::INTERNAL_SERVER_ERROR, error))?;

    Ok(Json(AddKnowledgeResponse {
        examples: s.knowledge_base.get_examples().len(),
    }))
}

#[derive(Serialize)]
pub struct DeleteKnowledgeResponse {
    removed: String,
    examples: usize,
}

pub async fn delete_knowledge(
    State(state): State<SharedState>,
    Path(index): Path<usize>,
) -> Result<Json<DeleteKnowledgeResponse>, (StatusCode, String)> {
    let mut s = state.write().await;

    let removed = s
        .knowledge_base
        .remove_example(index)
        .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;

    s.train_from_knowledge();
    let count = s.knowledge_base.get_examples().len();

    Ok(Json(DeleteKnowledgeResponse {
        removed: removed.input,
        examples: count,
    }))
}

#[derive(Deserialize)]
pub struct SaveRequest {
    path: String,
}

#[derive(Serialize)]
pub struct SaveResponse {
    success: bool,
    path: String,
}

pub async fn save_knowledge(
    State(state): State<SharedState>,
    Json(req): Json<SaveRequest>,
) -> Result<Json<SaveResponse>, (StatusCode, String)> {
    let s = state.read().await;
    workspace_save(
        &s.knowledge_base,
        safe_path(&req.path)?,
        FieldLimit::KNOWLEDGE_FILE,
    )?;

    Ok(Json(SaveResponse {
        success: true,
        path: req.path,
    }))
}

#[derive(Deserialize)]
pub struct LoadRequest {
    path: String,
}

#[derive(Serialize)]
pub struct LoadResponse {
    success: bool,
    examples: usize,
}

pub async fn load_knowledge(
    State(state): State<SharedState>,
    Json(req): Json<LoadRequest>,
) -> Result<Json<LoadResponse>, (StatusCode, String)> {
    let kb = workspace_knowledge(safe_path(&req.path)?, FieldLimit::KNOWLEDGE_FILE)?;

    let mut s = state.write().await;
    let count = kb.get_examples().len();
    s.knowledge_base = kb;

    s.train_from_knowledge();

    Ok(Json(LoadResponse {
        success: true,
        examples: count,
    }))
}

#[derive(Serialize)]
pub struct PdfUploadResponse {
    success: bool,
    added: usize,
    total: usize,
}

pub async fn upload_pdf(
    State(state): State<SharedState>,
    mut multipart: Multipart,
) -> Result<Json<PdfUploadResponse>, (StatusCode, String)> {
    let field = multipart
        .next_field()
        .await
        .map_err(|e| (StatusCode::BAD_REQUEST, format!("Multipart error: {}", e)))?
        .ok_or((StatusCode::BAD_REQUEST, "No file uploaded".to_string()))?;

    let filename = field
        .file_name()
        .and_then(|name| std::path::Path::new(name).file_name())
        .map(|name| name.to_string_lossy().chars().take(255).collect::<String>())
        .unwrap_or_else(|| "upload.pdf".to_owned());
    let data = field
        .bytes()
        .await
        .map_err(|e| (StatusCode::BAD_REQUEST, format!("Read error: {}", e)))?;

    let batch = tokio::task::spawn_blocking(move || -> Result<TrainingBatch, String> {
        let mut temporary = tempfile::Builder::new()
            .prefix("airust-upload-")
            .suffix(".pdf")
            .tempfile()
            .map_err(|error| format!("Temporary upload: {error}"))?;
        std::io::Write::write_all(&mut temporary, &data)
            .map_err(|error| format!("Temporary upload: {error}"))?;
        let loader = PdfLoader::new().with_limits(crate::PdfImportLimits::default());
        let mut examples = loader
            .pdf_to_training_examples(temporary.path())
            .map_err(|error| format!("PDF processing: {error}"))?;
        for example in &mut examples {
            if let Some(metadata) = example
                .metadata
                .as_mut()
                .and_then(serde_json::Value::as_object_mut)
            {
                metadata.insert(
                    "source_file".to_owned(),
                    serde_json::Value::String(filename.clone()),
                );
            }
        }
        Ok(examples
            .into_iter()
            .map(|example| (None, example))
            .collect())
    })
    .await
    .map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Task error: {}", e),
        )
    })?
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;

    let added = batch.len();
    let mut s = state.write().await;
    s.db.add_training_batch(&batch)
        .map_err(|error| (StatusCode::INTERNAL_SERVER_ERROR, error))?;
    for (_, example) in batch {
        s.knowledge_base.push_example(example);
    }

    s.train_from_knowledge();
    let total = s.knowledge_base.get_examples().len();

    Ok(Json(PdfUploadResponse {
        success: true,
        added,
        total,
    }))
}

pub async fn get_settings(
    State(state): State<SharedState>,
) -> Result<Json<HashMap<String, String>>, (StatusCode, String)> {
    let s = state.read().await;
    let settings =
        s.db.get_all_settings()
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    let mut map: HashMap<String, String> = settings.into_iter().collect();
    map.insert("language".to_owned(), "en".to_owned());
    Ok(Json(map))
}

pub async fn update_settings(
    State(state): State<SharedState>,
    Json(req): Json<HashMap<String, String>>,
) -> Result<Json<HashMap<String, String>>, (StatusCode, String)> {
    FieldLimit::count("settings", req.len(), FieldLimit::SETTINGS)?;
    for (key, value) in &req {
        FieldLimit::check("setting name", key, FieldLimit::NAME)?;
        FieldLimit::check("setting value", value, FieldLimit::TEXT)?;
    }
    let s = state.read().await;
    if req.get("language").is_some_and(|language| language != "en") {
        return Err((
            StatusCode::BAD_REQUEST,
            "The interface language is English".to_owned(),
        ));
    }
    s.db.set_settings(
        req.iter()
            .map(|(key, value)| (key.as_str(), value.as_str())),
    )
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    let settings =
        s.db.get_all_settings()
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    let mut map: HashMap<String, String> = settings.into_iter().collect();
    map.insert("language".to_owned(), "en".to_owned());
    Ok(Json(map))
}

pub async fn get_guide() -> String {
    include_str!("../../STARTUP.md").to_string()
}

pub async fn get_translations(
    State(state): State<SharedState>,
    Path(_lang): Path<String>,
) -> Result<Json<HashMap<String, String>>, (StatusCode, String)> {
    let s = state.read().await;
    let translations =
        s.db.get_translations("en")
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    let map: HashMap<String, String> = translations.into_iter().collect();
    Ok(Json(map))
}

#[derive(Deserialize)]
pub struct ChatsQuery {
    #[serde(default)]
    include_archived: bool,
}

pub async fn list_chats(
    State(state): State<SharedState>,
    Query(q): Query<ChatsQuery>,
) -> Result<Json<Vec<crate::web::db::ChatRow>>, (StatusCode, String)> {
    let s = state.read().await;
    let chats =
        s.db.list_chats(q.include_archived)
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    Ok(Json(chats))
}

#[derive(Deserialize)]
pub struct CreateChatRequest {
    #[serde(default)]
    title: String,
}

#[derive(Serialize)]
pub struct CreateChatResponse {
    id: i64,
    title: String,
}

pub async fn create_chat(
    State(state): State<SharedState>,
    Json(req): Json<CreateChatRequest>,
) -> Result<Json<CreateChatResponse>, (StatusCode, String)> {
    FieldLimit::check("chat title", &req.title, FieldLimit::NAME)?;
    let s = state.read().await;
    let title = if req.title.is_empty() {
        "New Chat".to_string()
    } else {
        req.title
    };
    let id =
        s.db.create_chat(&title)
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    Ok(Json(CreateChatResponse { id, title }))
}

pub async fn get_chat_messages(
    State(state): State<SharedState>,
    Path(id): Path<i64>,
) -> Result<Json<Vec<crate::web::db::MessageRow>>, (StatusCode, String)> {
    let s = state.read().await;
    let messages =
        s.db.get_messages(id)
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    Ok(Json(messages))
}

#[derive(Serialize)]
pub struct DeleteChatResponse {
    success: bool,
}

pub async fn delete_chat(
    State(state): State<SharedState>,
    Path(id): Path<i64>,
) -> Result<Json<DeleteChatResponse>, (StatusCode, String)> {
    let s = state.read().await;
    s.db.delete_chat(id)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    Ok(Json(DeleteChatResponse { success: true }))
}

#[derive(Serialize)]
pub struct ArchiveChatResponse {
    success: bool,
}

pub async fn archive_chat(
    State(state): State<SharedState>,
    Path(id): Path<i64>,
) -> Result<Json<ArchiveChatResponse>, (StatusCode, String)> {
    let s = state.read().await;
    s.db.archive_chat(id)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    Ok(Json(ArchiveChatResponse { success: true }))
}

pub async fn list_categories(
    State(state): State<SharedState>,
) -> Result<Json<Vec<crate::web::db::CategoryRow>>, (StatusCode, String)> {
    let s = state.read().await;
    let cats =
        s.db.list_categories()
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    Ok(Json(cats))
}

#[derive(Deserialize)]
pub struct CreateCategoryRequest {
    pub name: String,
    #[serde(default = "default_color")]
    pub color: String,
    #[serde(default)]
    pub description: String,
}

fn default_color() -> String {
    "#7c6ef0".to_string()
}

pub async fn create_category(
    State(state): State<SharedState>,
    Json(req): Json<CreateCategoryRequest>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    FieldLimit::check("category name", &req.name, FieldLimit::NAME)?;
    FieldLimit::check("category color", &req.color, FieldLimit::COLOR)?;
    FieldLimit::check("category description", &req.description, FieldLimit::TEXT)?;
    let s = state.read().await;
    let id =
        s.db.create_category(&req.name, &req.color, &req.description)
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    Ok(Json(serde_json::json!({"id": id})))
}

pub async fn delete_category(
    State(state): State<SharedState>,
    Path(id): Path<i64>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let s = state.read().await;
    s.db.delete_category(id)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    Ok(Json(serde_json::json!({"success": true})))
}

#[derive(Deserialize)]
pub struct TrainingDataQuery {
    #[serde(default)]
    pub category_id: Option<i64>,
}

pub async fn list_training_data(
    State(state): State<SharedState>,
    Query(q): Query<TrainingDataQuery>,
) -> Result<Json<Vec<crate::web::db::TrainingDataRow>>, (StatusCode, String)> {
    let s = state.read().await;
    let data =
        s.db.list_training_data(q.category_id)
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    Ok(Json(data))
}

#[derive(Deserialize)]
pub struct AddTrainingDataRequest {
    #[serde(default)]
    pub category_id: Option<i64>,
    pub input: String,
    #[serde(alias = "output_text")]
    pub output: String,
    #[serde(default = "default_format", alias = "output_format")]
    pub format: String,
    #[serde(default = "default_weight_f64")]
    pub weight: f64,
    #[serde(default)]
    pub metadata: Option<serde_json::Value>,
}

fn default_format() -> String {
    "text".to_string()
}
fn default_weight_f64() -> f64 {
    1.0
}

pub async fn add_training_data(
    State(state): State<SharedState>,
    Json(req): Json<AddTrainingDataRequest>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let mut s = state.write().await;
    let example = crate::TrainingExample {
        input: req.input,
        output: crate::web::db::decode_response(req.output, &req.format),
        weight: req.weight as f32,
        metadata: req.metadata,
    };
    validate_web_example(&example)?;
    let id = s
        .store_example(req.category_id, example)
        .map_err(|error| (StatusCode::INTERNAL_SERVER_ERROR, error))?;
    Ok(Json(
        serde_json::json!({"id": id, "examples": s.knowledge_base.get_examples().len()}),
    ))
}

pub async fn delete_training_data(
    State(state): State<SharedState>,
    Path(id): Path<i64>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let mut s = state.write().await;
    let rows =
        s.db.delete_training_data_and_reload(id)
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    s.load_training_rows(rows);
    let count = s.knowledge_base.get_examples().len();
    Ok(Json(
        serde_json::json!({"success": true, "examples": count}),
    ))
}

#[derive(Deserialize)]
pub struct TrainingImportItem {
    pub input: String,
    #[serde(alias = "output_text")]
    pub output: String,
    #[serde(default = "default_format", alias = "output_format")]
    pub format: String,
    #[serde(default = "default_weight_f64")]
    pub weight: f64,
    #[serde(default)]
    pub category_id: Option<i64>,
    #[serde(default)]
    pub metadata: Option<serde_json::Value>,
}

fn validate_web_example(example: &crate::TrainingExample) -> Result<(), (StatusCode, String)> {
    example
        .validate()
        .map_err(|error| (StatusCode::BAD_REQUEST, error.to_string()))?;
    if example.input.trim().is_empty()
        || example.input.len() > 1024 * 1024
        || example.output.to_string().len() > 1024 * 1024
    {
        return Err((
            StatusCode::BAD_REQUEST,
            "Training input and output are limited to 1 MiB; input must be nonempty".to_owned(),
        ));
    }
    Ok(())
}

type TrainingBatch = Vec<(Option<i64>, crate::TrainingExample)>;
type WebError = (StatusCode, String);

fn validated_import(items: Vec<TrainingImportItem>) -> Result<TrainingBatch, WebError> {
    if items.len() > 1000 {
        return Err((
            StatusCode::BAD_REQUEST,
            "Training imports are limited to 1000 items".to_owned(),
        ));
    }
    items
        .into_iter()
        .map(|item| {
            let example = crate::TrainingExample {
                input: item.input,
                output: crate::web::db::decode_response(item.output, &item.format),
                weight: item.weight as f32,
                metadata: item.metadata,
            };
            validate_web_example(&example)?;
            Ok((item.category_id, example))
        })
        .collect()
}

pub async fn import_training(
    State(state): State<SharedState>,
    Json(items): Json<Vec<TrainingImportItem>>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let batch = validated_import(items)?;
    let imported = batch.len();
    let mut s = state.write().await;
    s.db.add_training_batch(&batch)
        .map_err(|error| (StatusCode::INTERNAL_SERVER_ERROR, error))?;
    for (_, example) in batch {
        s.knowledge_base.push_example(example);
    }
    s.train_from_knowledge();
    Ok(Json(
        serde_json::json!({"imported": imported, "examples": s.knowledge_base.get_examples().len()}),
    ))
}

pub async fn export_training(
    State(state): State<SharedState>,
) -> Result<Json<Vec<crate::web::db::TrainingDataRow>>, (StatusCode, String)> {
    let s = state.read().await;
    let data =
        s.db.get_all_training_data()
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    Ok(Json(data))
}

pub async fn upload_json(
    State(state): State<SharedState>,
    mut multipart: Multipart,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let field = multipart
        .next_field()
        .await
        .map_err(|e| (StatusCode::BAD_REQUEST, format!("Multipart error: {}", e)))?
        .ok_or((StatusCode::BAD_REQUEST, "No file uploaded".to_string()))?;

    let data = field
        .bytes()
        .await
        .map_err(|e| (StatusCode::BAD_REQUEST, format!("Read error: {}", e)))?;

    let items: Vec<TrainingImportItem> = serde_json::from_slice(&data)
        .map_err(crate::input::json_error)
        .map_err(|e| (StatusCode::BAD_REQUEST, format!("JSON parse error: {}", e)))?;

    let batch = validated_import(items)?;
    let imported = batch.len();
    let mut s = state.write().await;
    s.db.add_training_batch(&batch)
        .map_err(|error| (StatusCode::INTERNAL_SERVER_ERROR, error))?;
    for (_, example) in batch {
        s.knowledge_base.push_example(example);
    }
    s.train_from_knowledge();
    Ok(Json(
        serde_json::json!({"imported": imported, "examples": s.knowledge_base.get_examples().len()}),
    ))
}

fn rebuild_kb_from_db(s: &mut crate::web::state::AppState) -> Result<(), String> {
    let rows = s.db.training_data_in_insertion_order()?;
    s.load_training_rows(rows);
    Ok(())
}

pub fn rebuild_kb_from_db_public(s: &mut crate::web::state::AppState) -> Result<(), String> {
    rebuild_kb_from_db(s)
}

fn workspace_knowledge(
    path: std::path::PathBuf,
    max_bytes: usize,
) -> Result<KnowledgeBase, (StatusCode, String)> {
    KnowledgeBase::load_bounded(path, max_bytes)
        .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))
}

fn workspace_save(
    kb: &KnowledgeBase,
    path: std::path::PathBuf,
    max_bytes: usize,
) -> Result<(), (StatusCode, String)> {
    kb.save_bounded(Some(path), Some(max_bytes))
        .map_err(|error| match error {
            crate::agent::AgentError::IoError(error)
                if error.kind() == std::io::ErrorKind::FileTooLarge =>
            {
                (
                    StatusCode::BAD_REQUEST,
                    format!("{error}; the existing file is unchanged"),
                )
            }
            error => (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()),
        })
}

fn safe_path(input: &str) -> Result<std::path::PathBuf, (StatusCode, String)> {
    let root = std::env::current_dir()
        .map_err(|error| (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()))?;
    confined_path(&root, input)
}

pub(crate) fn confined_path(
    root: &std::path::Path,
    input: &str,
) -> Result<std::path::PathBuf, (StatusCode, String)> {
    use std::path::Component;
    let reject = || {
        (StatusCode::FORBIDDEN, "Path must stay inside the workspace and cannot contain hidden or symbolic-link components".to_owned())
    };
    if input.is_empty() || input.contains('\\') || input.contains('\0') {
        return Err(reject());
    }
    let root = root.canonicalize().map_err(|_| reject())?;
    let mut resolved = root.clone();
    for component in std::path::Path::new(input).components() {
        match component {
            Component::CurDir => {}
            Component::Normal(name) if !name.to_string_lossy().starts_with('.') => {
                resolved.push(name)
            }
            _ => return Err(reject()),
        }
        match std::fs::symlink_metadata(&resolved) {
            Ok(metadata) if metadata.file_type().is_symlink() => return Err(reject()),
            Ok(_) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(_) => return Err(reject()),
        }
    }
    if !resolved.starts_with(&root) {
        return Err(reject());
    }
    Ok(resolved)
}

#[derive(Deserialize)]
pub struct FileListQuery {
    #[serde(default = "default_file_path")]
    pub path: String,
}

fn default_file_path() -> String {
    ".".to_string()
}

#[derive(Serialize)]
pub struct FileEntry {
    pub name: String,
    pub is_dir: bool,
    pub size: u64,
    pub modified: String,
}

pub async fn list_files(
    Query(q): Query<FileListQuery>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let path = safe_path(&q.path)?;
    if !path.exists() {
        return Err((StatusCode::NOT_FOUND, "Path not found".to_string()));
    }
    if !path.is_dir() {
        return Err((StatusCode::BAD_REQUEST, "Not a directory".to_string()));
    }

    let mut entries = Vec::new();
    let read_dir = std::fs::read_dir(path).map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Read dir error: {}", e),
        )
    })?;

    for entry in read_dir {
        let entry = entry.map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Entry error: {}", e),
            )
        })?;
        let filename = entry.file_name();
        if filename.to_string_lossy().starts_with('.')
            || entry
                .file_type()
                .map(|kind| kind.is_symlink())
                .unwrap_or(true)
        {
            continue;
        }
        let metadata = entry.metadata().map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Metadata error: {}", e),
            )
        })?;
        let modified = metadata
            .modified()
            .map(|t| {
                let datetime: chrono::DateTime<chrono::Utc> = t.into();
                datetime.format("%Y-%m-%d %H:%M").to_string()
            })
            .unwrap_or_default();
        entries.push(FileEntry {
            name: entry.file_name().to_string_lossy().to_string(),
            is_dir: metadata.is_dir(),
            size: metadata.len(),
            modified,
        });
    }

    entries.sort_by(|a, b| {
        b.is_dir
            .cmp(&a.is_dir)
            .then(a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });

    Ok(Json(
        serde_json::json!({"path": q.path, "entries": entries}),
    ))
}

#[derive(Deserialize)]
pub struct FileReadQuery {
    pub path: String,
}

pub async fn read_file(
    Query(q): Query<FileReadQuery>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let path = safe_path(&q.path)?;
    if !path.exists() {
        return Err((StatusCode::NOT_FOUND, "File not found".to_string()));
    }
    if !path.is_file() {
        return Err((StatusCode::BAD_REQUEST, "Not a file".to_string()));
    }
    if std::fs::metadata(&path)
        .map_err(|error| (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()))?
        .len()
        > 1024 * 1024
    {
        return Err((
            StatusCode::PAYLOAD_TOO_LARGE,
            "Text files are limited to 1 MiB".to_owned(),
        ));
    }
    let content = std::fs::read_to_string(&path).map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Read error: {}", e),
        )
    })?;
    Ok(Json(
        serde_json::json!({"path": q.path, "content": content}),
    ))
}

#[derive(Deserialize)]
pub struct FileWriteRequest {
    pub path: String,
    pub content: String,
}

pub async fn write_file(
    Json(req): Json<FileWriteRequest>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    if req.content.len() > 1024 * 1024 {
        return Err((
            StatusCode::PAYLOAD_TOO_LARGE,
            "Text files are limited to 1 MiB".to_owned(),
        ));
    }
    let path = safe_path(&req.path)?;
    if path.is_dir() {
        return Err((StatusCode::BAD_REQUEST, "Expected a file path".to_owned()));
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|error| (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()))?;
    }
    crate::persistence::atomic_write(&path, req.content.as_bytes())
        .map_err(|error| (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()))?;
    Ok(Json(serde_json::json!({"success": true, "path": req.path})))
}

#[derive(Deserialize)]
pub struct MkdirRequest {
    pub path: String,
}

pub async fn mkdir(
    Json(req): Json<MkdirRequest>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let path = safe_path(&req.path)?;
    std::fs::create_dir_all(&path)
        .map_err(|error| (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()))?;
    Ok(Json(serde_json::json!({"success": true, "path": req.path})))
}

#[derive(Deserialize)]
pub struct FileDeleteQuery {
    pub path: String,
}

pub async fn delete_file(
    Query(q): Query<FileDeleteQuery>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let path = safe_path(&q.path)?;
    if !path.exists() {
        return Err((StatusCode::NOT_FOUND, "Path not found".to_string()));
    }

    let cwd = std::env::current_dir()
        .unwrap_or_default()
        .canonicalize()
        .unwrap_or_default();
    if path == cwd {
        return Err((
            StatusCode::FORBIDDEN,
            "Cannot delete working directory".to_string(),
        ));
    }
    if path.is_dir() {
        std::fs::remove_dir_all(&path).map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Remove dir error: {}", e),
            )
        })?;
    } else {
        std::fs::remove_file(&path).map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Remove file error: {}", e),
            )
        })?;
    }
    Ok(Json(serde_json::json!({"success": true})))
}

#[derive(Deserialize)]
pub struct RenameRequest {
    pub from: String,
    pub to: String,
}

pub async fn rename_file(
    Json(req): Json<RenameRequest>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let from = safe_path(&req.from)?;
    let destination = safe_path(&req.to)?;
    std::fs::rename(&from, &destination).map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Rename error: {}", e),
        )
    })?;
    Ok(Json(serde_json::json!({"success": true})))
}

#[derive(Deserialize)]
pub struct CopyRequest {
    pub from: String,
    pub to: String,
}

pub async fn copy_file(
    Json(req): Json<CopyRequest>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let from = safe_path(&req.from)?;
    if from.is_dir() {
        return Err((
            StatusCode::BAD_REQUEST,
            "Cannot copy directories".to_string(),
        ));
    }
    let to = safe_path(&req.to)?;
    std::fs::copy(&from, &to).map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Copy error: {}", e),
        )
    })?;
    Ok(Json(serde_json::json!({"success": true})))
}

pub async fn list_vector_collections(
    State(state): State<SharedState>,
) -> Result<Json<Vec<crate::web::db::VectorCollectionRow>>, (StatusCode, String)> {
    let s = state.read().await;
    let cols =
        s.db.list_vector_collections()
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    Ok(Json(cols))
}

#[derive(Deserialize)]
pub struct CreateCollectionRequest {
    pub name: String,
    #[serde(default)]
    pub description: String,
}

pub async fn create_vector_collection(
    State(state): State<SharedState>,
    Json(req): Json<CreateCollectionRequest>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    FieldLimit::check("collection name", &req.name, FieldLimit::NAME)?;
    FieldLimit::check("collection description", &req.description, FieldLimit::TEXT)?;
    let s = state.read().await;
    let id =
        s.db.create_vector_collection(&req.name, &req.description)
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    Ok(Json(serde_json::json!({"id": id})))
}

pub async fn delete_vector_collection(
    State(state): State<SharedState>,
    Path(id): Path<i64>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let s = state.read().await;
    s.db.delete_vector_collection(id)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    Ok(Json(serde_json::json!({"success": true})))
}

#[derive(Deserialize)]
pub struct VectorEntriesQuery {
    pub collection_id: i64,
}

pub async fn list_vector_entries(
    State(state): State<SharedState>,
    Query(q): Query<VectorEntriesQuery>,
) -> Result<Json<Vec<crate::web::db::VectorEntryRow>>, (StatusCode, String)> {
    let s = state.read().await;
    let entries =
        s.db.list_vector_entries(q.collection_id)
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    Ok(Json(entries))
}

#[derive(Deserialize)]
pub struct AddVectorEntryRequest {
    pub collection_id: i64,
    pub content: String,
    #[serde(default = "default_metadata")]
    pub metadata_json: String,
}

fn default_metadata() -> String {
    "{}".to_string()
}

pub async fn add_vector_entry(
    State(state): State<SharedState>,
    Json(req): Json<AddVectorEntryRequest>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    FieldLimit::check("vector content", &req.content, FieldLimit::CONTENT)?;
    FieldLimit::check("vector metadata", &req.metadata_json, FieldLimit::METADATA)?;
    let s = state.read().await;

    let existing =
        s.db.vector_entries_for_scoring(req.collection_id)
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    let embedding = crate::web::vectordb::compute_embedding_for_storage(&req.content, &existing);
    let id =
        s.db.add_vector_entry(
            req.collection_id,
            &req.content,
            &req.metadata_json,
            &embedding,
        )
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    Ok(Json(serde_json::json!({"id": id})))
}

pub async fn delete_vector_entry(
    State(state): State<SharedState>,
    Path(id): Path<i64>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let s = state.read().await;
    s.db.delete_vector_entry(id)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    Ok(Json(serde_json::json!({"success": true})))
}

#[derive(Deserialize)]
pub struct VectorSearchRequest {
    pub collection_id: i64,
    pub query: String,
    #[serde(default = "default_vector_top_k")]
    pub top_k: usize,
}

fn default_vector_top_k() -> usize {
    5
}

pub async fn vector_search(
    State(state): State<SharedState>,
    Json(req): Json<VectorSearchRequest>,
) -> Result<Json<Vec<crate::web::vectordb::SearchResult>>, (StatusCode, String)> {
    let s = state.read().await;
    let entries =
        s.db.vector_entries_for_scoring(req.collection_id)
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    let results = crate::web::vectordb::similarity_search(&req.query, &entries, req.top_k);
    Ok(Json(results))
}

#[derive(Deserialize)]
pub struct DbPathQuery {
    pub path: String,
}

pub async fn db_tables(
    Query(q): Query<DbPathQuery>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let db_path = safe_path(&q.path)?;
    let conn =
        rusqlite::Connection::open_with_flags(&db_path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
            .map_err(|e| {
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    format!("Open error: {}", e),
                )
            })?;

    let tables = user_tables(&conn).map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Query error: {}", e),
        )
    })?;

    Ok(Json(serde_json::json!({"tables": tables})))
}

fn user_tables(conn: &rusqlite::Connection) -> rusqlite::Result<Vec<String>> {
    let mut stmt = conn.prepare(
        "SELECT name FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite\\_%' ESCAPE '\\' ORDER BY name",
    )?;
    let tables = stmt
        .query_map([], |row| row.get(0))?
        .filter_map(|r| r.ok())
        .collect();
    Ok(tables)
}

#[derive(Deserialize)]
pub struct DbQueryRequest {
    pub path: String,
    pub table: String,
    #[serde(default = "default_db_limit")]
    pub limit: i64,
    #[serde(default)]
    pub offset: i64,
}

fn default_db_limit() -> i64 {
    100
}

pub async fn db_query(
    Query(q): Query<DbQueryRequest>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let db_path = safe_path(&q.path)?;
    let conn =
        rusqlite::Connection::open_with_flags(&db_path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
            .map_err(|e| {
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    format!("Open error: {}", e),
                )
            })?;

    if !(1..=1000).contains(&q.limit) || q.offset < 0 {
        return Err((
            StatusCode::BAD_REQUEST,
            "Limit must be 1..=1000 and offset must be nonnegative".to_owned(),
        ));
    }

    if !q.table.chars().all(|c| c.is_alphanumeric() || c == '_') {
        return Err((StatusCode::BAD_REQUEST, "Invalid table name".to_string()));
    }

    let mut pragma = conn
        .prepare(&format!("PRAGMA table_info(\"{}\")", q.table))
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Pragma error: {}", e),
            )
        })?;
    let columns: Vec<(String, String)> = pragma
        .query_map([], |row| {
            Ok((row.get::<_, String>(1)?, row.get::<_, String>(2)?))
        })
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Pragma error: {}", e),
            )
        })?
        .filter_map(|r| r.ok())
        .collect();

    if columns.is_empty() {
        return Err((StatusCode::NOT_FOUND, "Table not found".to_string()));
    }

    let total: i64 = conn
        .query_row(
            &format!("SELECT COUNT(*) FROM \"{}\"", q.table),
            [],
            |row| row.get(0),
        )
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Count error: {}", e),
            )
        })?;

    let sql = format!(
        "SELECT * FROM \"{}\" LIMIT {} OFFSET {}",
        q.table, q.limit, q.offset
    );
    let mut stmt = conn.prepare(&sql).map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Query error: {}", e),
        )
    })?;

    let col_count = stmt.column_count();
    let mut rows: Vec<Vec<serde_json::Value>> = Vec::new();

    let mut result_rows = stmt.query([]).map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Query error: {}", e),
        )
    })?;

    while let Some(row) = result_rows.next().map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Row error: {}", e),
        )
    })? {
        let mut vals = Vec::new();
        for i in 0..col_count {
            let val: serde_json::Value = match row.get_ref(i) {
                Ok(rusqlite::types::ValueRef::Null) => serde_json::Value::Null,
                Ok(rusqlite::types::ValueRef::Integer(n)) => serde_json::json!(n),
                Ok(rusqlite::types::ValueRef::Real(f)) => serde_json::json!(f),
                Ok(rusqlite::types::ValueRef::Text(s)) => {
                    serde_json::Value::String(String::from_utf8_lossy(s).to_string())
                }
                Ok(rusqlite::types::ValueRef::Blob(b)) => {
                    serde_json::Value::String(format!("[BLOB {} bytes]", b.len()))
                }
                Err(_) => serde_json::Value::Null,
            };
            vals.push(val);
        }
        rows.push(vals);
    }

    let col_info: Vec<serde_json::Value> = columns
        .iter()
        .map(|(name, typ)| serde_json::json!({"name": name, "type": typ}))
        .collect();

    Ok(Json(serde_json::json!({
        "columns": col_info,
        "rows": rows,
        "total": total,
        "limit": q.limit,
        "offset": q.offset
    })))
}

#[derive(Deserialize)]
pub struct DbExecuteRequest {
    pub path: String,
    pub sql: String,
}

pub async fn db_execute(
    Json(req): Json<DbExecuteRequest>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let sql_upper = req.sql.trim().to_uppercase();

    if !sql_upper.starts_with("INSERT")
        && !sql_upper.starts_with("UPDATE")
        && !sql_upper.starts_with("DELETE")
    {
        return Err((
            StatusCode::BAD_REQUEST,
            "Only INSERT, UPDATE, DELETE allowed".to_string(),
        ));
    }

    let db_path = safe_path(&req.path)?;
    let conn = rusqlite::Connection::open(&db_path).map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Open error: {}", e),
        )
    })?;

    let affected = conn.execute(&req.sql, []).map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Execute error: {}", e),
        )
    })?;

    Ok(Json(
        serde_json::json!({"success": true, "affected": affected}),
    ))
}

#[derive(Serialize)]
pub struct TatoebaImportResponse {
    success: bool,
    imported: usize,
    skipped: usize,
    total: usize,
}

pub async fn import_tatoeba(
    State(state): State<SharedState>,
    mut multipart: Multipart,
) -> Result<Json<TatoebaImportResponse>, (StatusCode, String)> {
    let field = multipart
        .next_field()
        .await
        .map_err(|e| (StatusCode::BAD_REQUEST, format!("Multipart error: {}", e)))?
        .ok_or((StatusCode::BAD_REQUEST, "No file uploaded".to_string()))?;

    let data = field
        .bytes()
        .await
        .map_err(|e| (StatusCode::BAD_REQUEST, format!("Read error: {}", e)))?;

    let (pairs, skipped) = parse_tatoeba(&data)?;

    let imported = pairs.len();

    let mut s = state.write().await;
    s.db.add_training_batch(&pairs)
        .map_err(|error| (StatusCode::INTERNAL_SERVER_ERROR, error))?;
    for (_, example) in pairs {
        s.knowledge_base.push_example(example);
    }

    s.train_from_knowledge();
    let total = s.knowledge_base.get_examples().len();

    Ok(Json(TatoebaImportResponse {
        success: true,
        imported,
        skipped,
        total,
    }))
}

fn parse_tatoeba(data: &[u8]) -> Result<(TrainingBatch, usize), (StatusCode, String)> {
    let text = std::str::from_utf8(data)
        .map_err(|e| (StatusCode::BAD_REQUEST, format!("Invalid UTF-8: {}", e)))?;

    let mut pairs: TrainingBatch = Vec::new();
    let mut skipped = 0;

    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        FieldLimit::count(
            "Tatoeba rows",
            pairs.len() + skipped + 1,
            FieldLimit::TATOEBA_ROWS,
        )?;
        let mut parts = line.split('\t');
        if let (Some(src), Some(tgt)) = (parts.next(), parts.next()) {
            let src = src.trim();
            let tgt = tgt.trim();
            if !src.is_empty() && !tgt.is_empty() && src.len() >= 2 && tgt.len() >= 2 {
                pairs.push((
                    None,
                    crate::TrainingExample {
                        input: src.to_string(),
                        output: ResponseFormat::Text(tgt.to_string()),
                        weight: 1.0,
                        metadata: None,
                    },
                ));
            } else {
                skipped += 1;
            }
        } else {
            skipped += 1;
        }
    }

    Ok((pairs, skipped))
}

#[cfg(test)]
mod security_tests {
    use super::*;

    #[test]
    fn workspace_knowledge_files_are_bounded_and_must_be_regular_files() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("knowledge.json");
        let mut kb = KnowledgeBase::new();
        kb.add_example("Grüße".into(), "東京".to_string(), 1.0);
        kb.save(Some(path.clone())).unwrap();
        let bytes = std::fs::metadata(&path).unwrap().len() as usize;
        let loaded = workspace_knowledge(path.clone(), bytes).unwrap();
        assert_eq!(loaded.get_examples().len(), 1);
        let (status, _) = workspace_knowledge(path, bytes - 1).err().unwrap();
        assert_eq!(status, StatusCode::BAD_REQUEST);
        let (status, _) = workspace_knowledge(dir.path().to_path_buf(), bytes)
            .err()
            .unwrap();
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(FieldLimit::KNOWLEDGE_FILE, 64 * 1024 * 1024);
    }

    #[test]
    fn workspace_saves_stay_loadable_and_keep_the_old_file_above_the_limit() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("knowledge.json");
        let mut kb = KnowledgeBase::new();
        for i in 0..4 {
            kb.add_example(format!("Grüße {i}"), format!("東京 {i}"), 1.0);
        }
        let compact = serde_json::to_vec(kb.get_examples()).unwrap();
        let pretty = serde_json::to_vec_pretty(kb.get_examples()).unwrap();
        assert!(compact.len() < pretty.len());
        let examples = |kb: &KnowledgeBase| serde_json::to_vec(kb.get_examples()).unwrap();
        let names = || {
            let mut names: Vec<_> = std::fs::read_dir(dir.path())
                .unwrap()
                .map(|entry| entry.unwrap().file_name().into_string().unwrap())
                .collect();
            names.sort();
            names
        };
        std::fs::write(&path, &compact).unwrap();
        let imported = workspace_knowledge(path.clone(), compact.len()).unwrap();
        assert_eq!(examples(&imported), compact);
        for limit in [compact.len(), pretty.len() - 1] {
            let (status, message) = workspace_save(&imported, path.clone(), limit).unwrap_err();
            assert_eq!(status, StatusCode::BAD_REQUEST);
            assert!(message.contains(&limit.to_string()), "{message}");
            assert!(message.contains("unchanged"), "{message}");
            assert_eq!(std::fs::read(&path).unwrap(), compact);
            assert_eq!(names(), ["knowledge.json"]);
            let kept = workspace_knowledge(path.clone(), compact.len()).unwrap();
            assert_eq!(examples(&kept), compact);
        }
        workspace_save(&imported, path.clone(), pretty.len()).unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), pretty);
        assert_eq!(names(), ["knowledge.json"]);
        let reloaded = workspace_knowledge(path.clone(), pretty.len()).unwrap();
        assert_eq!(examples(&reloaded), compact);
    }

    #[test]
    fn file_paths_reject_traversal_hidden_names_and_existing_symlink_ancestors() {
        let workspace = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        assert!(confined_path(workspace.path(), "notes/new.txt").is_ok());
        for path in [
            "../outside",
            "/tmp/outside",
            "notes/../../outside",
            ".git/config",
            "notes/.env",
            "notes\\secret",
        ] {
            assert!(confined_path(workspace.path(), path).is_err(), "{path}");
        }
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(outside.path(), workspace.path().join("link")).unwrap();
            assert!(confined_path(workspace.path(), "link/new.txt").is_err());
            assert!(confined_path(workspace.path(), "link/new-directory/file.txt").is_err());
            assert!(confined_path(workspace.path(), "link").is_err());
        }
    }

    #[test]
    fn the_table_listing_hides_only_sqlite_internal_tables() {
        let conn = rusqlite::Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "CREATE TABLE notes (id INTEGER PRIMARY KEY AUTOINCREMENT, body TEXT);
             INSERT INTO notes (body) VALUES ('x');
             CREATE TABLE sqlitex (id INTEGER);
             CREATE TABLE sqlite1 (id INTEGER);",
        )
        .unwrap();
        let internal: i64 = conn
            .query_row(
                "SELECT count(*) FROM sqlite_master WHERE name = 'sqlite_sequence'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(internal, 1);
        assert_eq!(user_tables(&conn).unwrap(), ["notes", "sqlite1", "sqlitex"]);
    }

    #[test]
    fn ordinary_queries_cannot_change_interface_settings() {
        assert!(
            detect_settings_command("How do I make a light Rust package?", || unreachable!())
                .is_none()
        );
        let command = detect_settings_command("/settings theme light", || None).unwrap();
        assert_eq!(
            command.changes,
            vec![("theme".to_owned(), "light".to_owned())]
        );
    }
    #[test]
    fn field_limits_reject_oversized_values_and_counts_before_storage() {
        assert!(FieldLimit::check("name", &"a".repeat(FieldLimit::NAME), FieldLimit::NAME).is_ok());
        let error = FieldLimit::check("name", &"a".repeat(FieldLimit::NAME + 1), FieldLimit::NAME)
            .unwrap_err();
        assert_eq!(error.0, StatusCode::PAYLOAD_TOO_LARGE);
        assert!(FieldLimit::check("name", &"ä".repeat(129), FieldLimit::NAME).is_err());
        assert!(
            FieldLimit::count("rows", FieldLimit::TATOEBA_ROWS, FieldLimit::TATOEBA_ROWS).is_ok()
        );
        assert!(FieldLimit::count(
            "rows",
            FieldLimit::TATOEBA_ROWS + 1,
            FieldLimit::TATOEBA_ROWS
        )
        .is_err());
    }

    #[test]
    fn training_requests_validate_weights_and_bounds_before_mutation() {
        let make = |weight| TrainingImportItem {
            input: "valid".to_owned(),
            output: "answer".to_owned(),
            format: "text".to_owned(),
            weight,
            category_id: None,
            metadata: None,
        };
        assert!(validated_import(vec![make(1.0), make(f64::MAX)]).is_err());
        assert!(validated_import(vec![make(-1.0)]).is_err());
        assert!(validated_import((0..1001).map(|_| make(1.0)).collect()).is_err());
        assert!(validated_import(vec![make(0.0)]).is_ok());
    }
}

#[cfg(test)]
mod persistence_tests {
    use super::*;
    use crate::web::state::AppState;

    #[tokio::test]
    async fn pdf_upload_keeps_document_order_metadata_and_atomic_publication() {
        use axum::{body::Body, extract::FromRequest, http::Request};
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/pdf/sentences.pdf");
        let mut expected = PdfLoader::new().pdf_to_training_examples(&path).unwrap();
        assert!(!expected.is_empty());
        for example in &mut expected {
            example.metadata.as_mut().unwrap()["source_file"] =
                serde_json::json!("upload-name.pdf");
        }
        let expected = serde_json::to_value(expected).unwrap();
        let data = std::fs::read(path).unwrap();
        let (directory, state) = AppState::for_tests(&[]);
        for fail in [true, false] {
            let db = state.read().await.db.clone();
            if fail {
                db.conn.lock().unwrap().execute_batch("CREATE TEMP TRIGGER reject_pdf BEFORE INSERT ON training_data BEGIN SELECT RAISE(ABORT, 'reject pdf'); END").unwrap();
            } else {
                db.conn
                    .lock()
                    .unwrap()
                    .execute_batch("DROP TRIGGER reject_pdf")
                    .unwrap();
            }
            let mut body = b"--fixture\r\nContent-Disposition: form-data; name=\"file\"; filename=\"upload-name.pdf\"\r\nContent-Type: application/pdf\r\n\r\n".to_vec();
            body.extend_from_slice(&data);
            body.extend_from_slice(b"\r\n--fixture--\r\n");
            let request = Request::post("/api/pdf/upload")
                .header("content-type", "multipart/form-data; boundary=fixture")
                .body(Body::from(body))
                .unwrap();
            let upload = Multipart::from_request(request, &()).await.unwrap();
            let result = upload_pdf(State(state.clone()), upload).await;
            let stored: Vec<_> = db
                .training_data_in_insertion_order()
                .unwrap()
                .into_iter()
                .map(|row| row.into_example())
                .collect();
            let s = state.read().await;
            if fail {
                assert!(
                    matches!(result, Err((StatusCode::INTERNAL_SERVER_ERROR, ref e)) if e.contains("reject pdf"))
                );
                assert!(s.knowledge_base.get_examples().is_empty() && stored.is_empty());
            } else {
                let Json(response) = result.unwrap();
                assert_eq!(response.added, stored.len());
                assert_eq!(response.total, stored.len());
                assert_eq!(serde_json::to_value(stored).unwrap(), expected);
                assert_eq!(
                    serde_json::to_value(s.knowledge_base.get_examples()).unwrap(),
                    expected
                );
            }
        }
        drop(state);
        let reopened = AppState::restarted_for_tests(&directory);
        let reopened = reopened.read().await;
        let embedded = KnowledgeBase::from_embedded().get_examples().len();
        assert_eq!(
            serde_json::to_value(&reopened.knowledge_base.get_examples()[embedded..]).unwrap(),
            expected
        );
    }

    struct Session {
        directory: tempfile::TempDir,
        state: SharedState,
        asked: Vec<String>,
    }

    impl Session {
        async fn new() -> Self {
            let (directory, state) = AppState::for_tests(&[]);
            rebuild_kb_from_db(&mut *state.write().await).unwrap();
            Self {
                directory,
                state,
                asked: Vec::new(),
            }
        }

        async fn train(&mut self, input: &str, output: &str) -> i64 {
            self.asked.push(input.to_owned());
            let Json(reply) = add_training_data(
                State(self.state.clone()),
                Json(AddTrainingDataRequest {
                    category_id: None,
                    input: input.to_owned(),
                    output: output.to_owned(),
                    format: "markdown".to_owned(),
                    weight: 1.0,
                    metadata: Some(serde_json::json!({"source": "test"})),
                }),
            )
            .await
            .unwrap();
            reply["id"].as_i64().unwrap()
        }

        async fn know(&mut self, input: &str, output: &str, weight: f32) {
            self.asked.push(input.to_owned());
            let before = self.state.read().await.knowledge_base.get_examples().len();
            let Json(reply) = add_knowledge(
                State(self.state.clone()),
                Json(AddKnowledgeRequest {
                    input: input.to_owned(),
                    output: output.to_owned(),
                    weight,
                }),
            )
            .await
            .unwrap();
            assert_eq!(reply.examples, before + 1);
        }

        async fn approve(&mut self, items: &[(&str, &str, Option<&str>)]) -> serde_json::Value {
            let db = self.state.read().await.db.clone();
            for (input, output, url) in items {
                self.asked.push((*input).to_owned());
                db.insert_approved_data(None, input, output, 1.0, *url)
                    .unwrap();
            }
            let Json(reply) = crate::web::bots::routes::add_to_kb(State(self.state.clone()))
                .await
                .unwrap();
            reply
        }

        async fn delete(&self, id: i64) {
            let Json(reply) = delete_training_data(State(self.state.clone()), Path(id))
                .await
                .unwrap();
            assert_eq!(reply["success"], true);
        }

        async fn queries(&self, extra: &[&str]) -> Vec<String> {
            let mut asked = self.asked.clone();
            asked.extend(extra.iter().map(|query| (*query).to_owned()));
            self.state.read().await.probe_queries(&asked)
        }

        async fn snapshot(
            state: &SharedState,
            queries: &[String],
        ) -> (serde_json::Value, Vec<String>) {
            let s = state.read().await;
            (
                serde_json::to_value(s.knowledge_base.get_examples()).unwrap(),
                s.answers(queries),
            )
        }

        async fn assert_rebuild_keeps(&self, step: &str) {
            let queries = self.queries(&[]).await;
            let before = Self::snapshot(&self.state, &queries).await;
            assert_eq!(
                before.1,
                self.state.read().await.retrained_answers(&queries),
                "{step}: agents"
            );
            rebuild_kb_from_db(&mut *self.state.write().await).unwrap();
            assert_eq!(
                Self::snapshot(&self.state, &queries).await,
                before,
                "{step}: rebuild"
            );
        }

        fn database(&self) -> rusqlite::Connection {
            rusqlite::Connection::open(self.directory.path().join("airust.db")).unwrap()
        }
    }

    #[tokio::test]
    async fn every_route_sequence_matches_a_rebuild_and_a_restart() {
        let mut session = Session::new().await;
        session.assert_rebuild_keeps("start").await;
        let first = session.train("Was ist Ownership?", "Antwort T1").await;
        session.assert_rebuild_keeps("training").await;
        session.know("Größe und Straße", "Wissen K1", 1.5).await;
        session.assert_rebuild_keeps("knowledge").await;
        let reply = session
            .approve(&[
                (
                    "Frage zur Größe",
                    "Bot-Antwort 1",
                    Some("https://example.org/a"),
                ),
                ("Was ist Ownership?", "Bot-Antwort 2", None),
            ])
            .await;
        assert_eq!(reply["added"], 2);
        session.assert_rebuild_keeps("approved").await;
        session.know("Was ist Ownership?", "Wissen K2", 1.0).await;
        session.assert_rebuild_keeps("duplicate").await;
        session.delete(first).await;
        session.assert_rebuild_keeps("delete").await;
        let reply = session.approve(&[]).await;
        assert_eq!(reply["added"], 0);
        session.assert_rebuild_keeps("approved again").await;

        let db = session.state.read().await.db.clone();
        let approved: HashMap<String, i64> = db
            .get_approved_data()
            .unwrap()
            .into_iter()
            .map(|item| (item.input, item.id))
            .collect();
        assert!(db.get_unadded_approved_data().unwrap().is_empty());
        let stored = db.training_data_in_insertion_order().unwrap();
        let rows: Vec<_> = stored
            .iter()
            .map(|row| {
                (
                    row.category_id,
                    row.input.as_str(),
                    row.output_text.as_str(),
                    row.output_format.as_str(),
                    row.weight,
                    row.metadata.clone(),
                )
            })
            .collect();
        assert_eq!(
            rows,
            [
                (None, "Größe und Straße", "Wissen K1", "text", 1.5, None),
                (
                    None,
                    "Frage zur Größe",
                    "Bot-Antwort 1",
                    "text",
                    1.0,
                    Some(
                        serde_json::json!({"approved_data_id": approved["Frage zur Größe"], "source_url": "https://example.org/a"})
                    ),
                ),
                (
                    None,
                    "Was ist Ownership?",
                    "Bot-Antwort 2",
                    "text",
                    1.0,
                    Some(
                        serde_json::json!({"approved_data_id": approved["Was ist Ownership?"], "source_url": null})
                    ),
                ),
                (None, "Was ist Ownership?", "Wissen K2", "text", 1.0, None),
            ]
        );
        let ascending: Vec<i64> = stored.iter().map(|row| row.id).collect();
        let listed: Vec<i64> = db
            .get_all_training_data()
            .unwrap()
            .iter()
            .map(|row| row.id)
            .collect();
        assert!(ascending.windows(2).all(|pair| pair[0] < pair[1]));
        assert_eq!(
            listed,
            ascending.iter().rev().copied().collect::<Vec<_>>(),
            "the list keeps its newest-first order"
        );

        let queries = session.queries(&[]).await;
        let before = Session::snapshot(&session.state, &queries).await;
        let restarted = AppState::restarted_for_tests(&session.directory);
        assert_eq!(
            Session::snapshot(&restarted, &queries).await,
            before,
            "restart"
        );
    }

    #[tokio::test]
    async fn a_failed_knowledge_write_changes_nothing() {
        let mut session = Session::new().await;
        session.know("Größe und Straße", "Wissen K1", 1.0).await;
        session
            .database()
            .execute_batch(
                "CREATE TRIGGER fail_store BEFORE INSERT ON training_data \
                 BEGIN SELECT RAISE(ABORT, 'injected'); END;",
            )
            .unwrap();
        let queries = session.queries(&["Was ist ein Borrow?"]).await;
        let before = Session::snapshot(&session.state, &queries).await;
        let (status, message) = add_knowledge(
            State(session.state.clone()),
            Json(AddKnowledgeRequest {
                input: "Was ist ein Borrow?".to_owned(),
                output: "Wissen K2".to_owned(),
                weight: 1.0,
            }),
        )
        .await
        .err()
        .expect("the write must fail");
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert!(message.contains("injected"), "{message}");
        assert_eq!(Session::snapshot(&session.state, &queries).await, before);
        let stored = session
            .state
            .read()
            .await
            .db
            .training_data_in_insertion_order()
            .unwrap();
        assert_eq!(stored.len(), 1);
    }

    #[tokio::test]
    async fn a_failed_reload_keeps_the_deleted_row_and_the_knowledge() {
        let mut session = Session::new().await;
        let first = session.train("Was ist Ownership?", "Antwort T1").await;
        session.train("Größe und Straße", "Antwort T2").await;
        session
            .database()
            .execute_batch(
                "INSERT INTO training_data (input, output_text, metadata_json) \
                 VALUES ('kaputt', 'kaputt', '{');",
            )
            .unwrap();
        let queries = session.queries(&[]).await;
        let before = Session::snapshot(&session.state, &queries).await;
        let (status, message) = delete_training_data(State(session.state.clone()), Path(first))
            .await
            .unwrap_err();
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert!(message.contains("Row error"), "{message}");
        let kept: i64 = session
            .database()
            .query_row(
                "SELECT COUNT(*) FROM training_data WHERE id = ?1",
                [first],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(kept, 1, "the deletion is rolled back");
        assert_eq!(Session::snapshot(&session.state, &queries).await, before);
    }
}

#[cfg(test)]
mod vector_route_tests {
    use super::*;
    use crate::web::state::AppState;
    use crate::web::vectordb::{
        build_vocabulary, compute_doc_frequencies, similarity_search, tfidf_vector, SearchResult,
    };

    type Signature = Vec<(i64, u64, String, String)>;

    fn signature(results: &[SearchResult]) -> Signature {
        results
            .iter()
            .map(|r| {
                (
                    r.entry_id,
                    r.score.to_bits(),
                    r.content.clone(),
                    r.metadata_json.clone(),
                )
            })
            .collect()
    }

    async fn add(state: &SharedState, collection_id: i64, content: &str, n: usize) {
        let Json(_) = add_vector_entry(
            State(state.clone()),
            Json(AddVectorEntryRequest {
                collection_id,
                content: content.to_owned(),
                metadata_json: format!("{{\"n\":{n}}}"),
            }),
        )
        .await
        .unwrap();
    }

    #[tokio::test]
    async fn search_and_insert_without_stored_vectors_match_the_full_rows() {
        let (_directory, state) = AppState::for_tests(&[]);
        let db = state.read().await.db.clone();
        let collection = db.create_vector_collection("probe", "").unwrap();
        let other = db.create_vector_collection("other", "").unwrap();
        let contents = [
            "Rust ownership and borrowing",
            "",
            "Ownership moves values; borrowing lends them",
            "Straße Größe Übermaß straße",
            "lifetimes tie borrows to scopes",
            "rust rust rust",
            "zero cost abstractions in Rust",
            "!!! ???",
            "borrowing borrowing ownership",
            "Rust ownership and borrowing",
        ];
        for (n, content) in contents.iter().enumerate() {
            let before = db.list_vector_entries(collection).unwrap();
            let mut docs: Vec<&str> = before.iter().map(|row| row.content.as_str()).collect();
            docs.push(content);
            let expected = tfidf_vector(
                content,
                &build_vocabulary(&docs),
                &compute_doc_frequencies(&docs),
                docs.len() as f64,
            );
            add(&state, collection, content, n).await;
            add(&state, other, "rust ownership elsewhere", n).await;
            let stored = db.list_vector_entries(collection).unwrap();
            assert_eq!(
                stored[0].embedding_json,
                serde_json::to_string(&expected).unwrap(),
                "stored vector of entry {n} equals the one computed from full rows"
            );
        }

        let full = db.list_vector_entries(collection).unwrap();
        let scoring = db.vector_entries_for_scoring(collection).unwrap();
        assert_eq!(full.len(), contents.len());
        assert!(full.iter().all(|row| row.embedding_json.len() > 2));
        assert_eq!(
            full.iter()
                .map(|r| (r.id, r.collection_id, &r.content, &r.metadata_json))
                .collect::<Vec<_>>(),
            scoring
                .iter()
                .map(|r| (r.id, r.collection_id, &r.content, &r.metadata_json))
                .collect::<Vec<_>>()
        );
        assert!(scoring
            .iter()
            .all(|row| row.embedding_json.is_empty() && row.created_at.is_empty()));

        for query in [
            "rust ownership",
            "borrowing",
            "straße",
            "unknown words only",
            "",
            "Rust",
        ] {
            for top_k in [0, 1, 3, 20] {
                let Json(results) = vector_search(
                    State(state.clone()),
                    Json(VectorSearchRequest {
                        collection_id: collection,
                        query: query.to_owned(),
                        top_k,
                    }),
                )
                .await
                .unwrap();
                assert_eq!(
                    signature(&results),
                    signature(&similarity_search(query, &full, top_k)),
                    "query {query:?}, top_k {top_k}"
                );
            }
        }
    }
}

#[cfg(test)]
mod small_list_tests {
    use super::*;
    #[tokio::test]
    async fn whole_page_matches_collect_then_slice() {
        let (_dir, state) =
            crate::web::state::AppState::for_tests(&["GrÜße", "東京", "ABC", "🙂abc"]);
        for term in [
            None,
            Some(""),
            Some("ü"),
            Some("ANTWORT"),
            Some("東京"),
            Some("AbC"),
            Some("absent"),
        ] {
            for (offset, limit) in [
                (0, 0),
                (0, 1),
                (1, 3),
                (3, usize::MAX),
                (usize::MAX, usize::MAX),
                (0, usize::MAX),
            ] {
                let s = state.read().await;
                let examples = s.knowledge_base.get_examples();
                let lower = term.unwrap_or("").to_lowercase();
                let hits: Vec<_> = examples
                    .iter()
                    .enumerate()
                    .filter(|(_, e)| {
                        e.input.to_lowercase().contains(&lower)
                            || String::from(e.output.clone())
                                .to_lowercase()
                                .contains(&lower)
                    })
                    .collect();
                let expected = KnowledgeListResponse {
                    total: examples.len(),
                    filtered: hits.len(),
                    offset,
                    limit,
                    entries: hits
                        .into_iter()
                        .skip(offset)
                        .take(limit)
                        .map(|(index, e)| KnowledgeEntry {
                            index,
                            input: e.input.clone(),
                            output: String::from(e.output.clone()),
                            weight: e.weight,
                        })
                        .collect(),
                };
                drop(s);
                let actual = list_knowledge(
                    State(state.clone()),
                    Query(KnowledgeQuery {
                        search: term.map(str::to_owned),
                        offset,
                        limit,
                    }),
                )
                .await
                .0;
                assert_eq!(
                    serde_json::to_vec(&actual).unwrap(),
                    serde_json::to_vec(&expected).unwrap()
                );
            }
        }
    }
}

#[cfg(test)]
mod small_settings_tests {
    use super::*;
    #[tokio::test]
    async fn chat_pair_survives_reopen_or_rolls_back_both_messages_and_timestamp() {
        use crate::web::{db::Database, state::AppState};
        for fail in [true, false] {
            let (directory, state) = AppState::for_tests(&["Frage"]);
            let chat = {
                let s = state.read().await;
                let id = s.db.create_chat("Test").unwrap();
                s.db.add_message(id, "user", "bereits gespeichert", None)
                    .unwrap();
                let conn = s.db.conn.lock().unwrap();
                conn.execute("UPDATE chats SET updated_at='before' WHERE id=?1", [id])
                    .unwrap();
                if fail {
                    conn.execute_batch("CREATE TEMP TRIGGER reject_reply BEFORE INSERT ON messages WHEN NEW.role='bot'
                        BEGIN SELECT RAISE(ABORT,'forced second insert'); END").unwrap();
                }
                id
            };
            let ask = |id| {
                query(
                    State(state.clone()),
                    Json(QueryRequest {
                        input: "Frage".into(),
                        add_context: false,
                        chat_id: id,
                    }),
                )
            };
            let Json(expected) = ask(None).await.unwrap();
            let Json(reply) = ask(Some(chat)).await.unwrap();
            assert_eq!(
                serde_json::to_vec(&reply).unwrap(),
                serde_json::to_vec(&expected).unwrap()
            );
            drop(state);
            let reopened =
                Database::open(directory.path().join("airust.db").to_str().unwrap()).unwrap();
            let rows = reopened.get_messages(chat).unwrap();
            let updated: String = reopened
                .conn
                .lock()
                .unwrap()
                .query_row("SELECT updated_at FROM chats WHERE id=?1", [chat], |row| {
                    row.get(0)
                })
                .unwrap();
            assert_eq!(rows[0].content, "bereits gespeichert");
            if fail {
                assert_eq!(rows.len(), 1);
                assert_eq!(updated, "before");
            } else {
                assert_eq!(rows.len(), 3);
                assert!(rows[1].id < rows[2].id);
                assert_eq!(
                    (&*rows[1].role, &*rows[1].content, rows[1].confidence),
                    ("user", "Frage", None)
                );
                assert_eq!(
                    (&*rows[2].role, &*rows[2].content, rows[2].confidence),
                    (
                        "bot",
                        reply.response.as_str(),
                        Some(f64::from(reply.confidence))
                    )
                );
                assert_ne!(updated, "before");
            }
        }
    }

    #[tokio::test]
    async fn chat_updates_each_active_context_and_preserves_wire_answers() {
        use crate::context_agent::{ContextAgent, ContextFormat};
        use crate::tfidf_agent::TfidfAgent;
        use crate::web::state::{AgentWrapper, AppState};
        use std::sync::{Arc, Mutex};
        for answer in [
            ResponseFormat::Text("Grüße".into()),
            ResponseFormat::Markdown("*Grüße*".into()),
            ResponseFormat::Json(serde_json::json!({"é": [1, 2]})),
        ] {
            let (_dir, state) = AppState::for_tests(&[]);
            let histories = Arc::new(Mutex::new(Vec::new()));
            {
                let mut s = state.write().await;
                s.agents.retain(|a| matches!(a, AgentWrapper::Exact(_)));
                s.knowledge_base.push_example(crate::TrainingExample {
                    input: "question".into(),
                    output: answer.clone(),
                    metadata: None,
                    weight: 1.0,
                });
                for index in 0..2 {
                    let histories = histories.clone();
                    let format = ContextFormat::Custom(Box::new(move |history| {
                        histories
                            .lock()
                            .unwrap()
                            .push((index, serde_json::to_value(history).unwrap()));
                        String::new()
                    }));
                    s.agents.push(AgentWrapper::Context(
                        ContextAgent::new(TfidfAgent::new(), 5).with_context_format(format),
                    ));
                }
                s.train_from_knowledge();
                s.active_agents = vec!["exact".into()];
            }
            for (enabled, add_context) in
                [(false, true), (true, false), (true, true), (true, false)]
            {
                if enabled {
                    state.write().await.active_agents = vec!["exact".into(), "context".into()];
                }
                let Json(reply) = query(
                    State(state.clone()),
                    Json(QueryRequest {
                        input: "question".into(),
                        add_context,
                        chat_id: None,
                    }),
                )
                .await
                .unwrap();
                assert_eq!(reply.response, String::from(answer.clone()));
                assert_eq!(reply.agent, "exact");
            }
            let expected = serde_json::json!([["question", answer]]);
            let empty = serde_json::json!([]);
            assert_eq!(
                *histories.lock().unwrap(),
                [
                    (0, empty.clone()),
                    (1, empty.clone()),
                    (0, empty.clone()),
                    (1, empty),
                    (0, expected.clone()),
                    (1, expected)
                ]
            );
        }
    }

    #[tokio::test]
    async fn prefix_answers_chat_and_persistent_colors() {
        for theme in [None, Some("light")] {
            let (_dir, state) = crate::web::state::AppState::for_tests(&["rust"]);
            let db = state.read().await.db.clone();
            db.conn
                .lock()
                .unwrap()
                .execute("DELETE FROM settings WHERE key='theme'", [])
                .unwrap();
            if let Some(value) = theme {
                db.set_setting("theme", value).unwrap();
            }
            let id = db.create_chat("settings").unwrap();
            for input in [
                "rust",
                "/settings",
                "/settingsx red",
                "/Settings red",
                " /settings red",
                "/settings nonsense",
                "/settings red",
            ] {
                let s = state.read().await;
                let key = format!("{}.accent_color", theme.unwrap_or("dark"));
                let mut settings: std::collections::BTreeMap<_, _> =
                    db.get_all_settings().unwrap().into_iter().collect();
                let expected = if input == "/settings red" {
                    settings.insert(key.clone(), "#e05566".into());
                    QueryResponse {
                        response: "Settings updated: red".into(),
                        confidence: 1.0,
                        agent: s.active_agents_display(),
                        agents_used: None,
                        settings_changed: Some(vec![SettingsChange {
                            key,
                            value: "#e05566".into(),
                        }]),
                        metadata: None,
                    }
                } else {
                    let (p, agent) = s.query_best(input);
                    QueryResponse {
                        response: p.response.into(),
                        confidence: p.confidence,
                        agent,
                        agents_used: Some(s.active_agents.clone()),
                        settings_changed: None,
                        metadata: p.metadata,
                    }
                };
                drop(s);
                let before = db.get_messages(id).unwrap().len();
                let actual = query(
                    State(state.clone()),
                    Json(QueryRequest {
                        input: input.into(),
                        add_context: false,
                        chat_id: Some(id),
                    }),
                )
                .await
                .unwrap()
                .0;
                assert_eq!(
                    serde_json::to_vec(&actual).unwrap(),
                    serde_json::to_vec(&expected).unwrap()
                );
                assert_eq!(
                    db.get_all_settings()
                        .unwrap()
                        .into_iter()
                        .collect::<std::collections::BTreeMap<_, _>>(),
                    settings
                );
                let rows = db.get_messages(id).unwrap();
                assert_eq!(rows.len(), before + 2);
                assert_eq!(
                    (
                        &*rows[before].role,
                        &*rows[before].content,
                        rows[before].confidence
                    ),
                    ("user", input, None)
                );
                assert_eq!(
                    (
                        &*rows[before + 1].role,
                        &*rows[before + 1].content,
                        rows[before + 1].confidence
                    ),
                    (
                        "bot",
                        expected.response.as_str(),
                        Some(f64::from(expected.confidence))
                    )
                );
            }
        }
    }
}

#[cfg(test)]
mod delete_transaction_tests {
    use super::*;
    use crate::web::state::AppState;
    use rusqlite::{types::Value, Connection};

    fn snapshot(conn: &Connection, tables: &[&str]) -> Vec<Vec<Vec<Value>>> {
        tables
            .iter()
            .map(|table| {
                let mut query = conn
                    .prepare(&format!("SELECT * FROM {table} ORDER BY id"))
                    .unwrap();
                let columns = query.column_count();
                query
                    .query_map([], |row| (0..columns).map(|i| row.get(i)).collect())
                    .unwrap()
                    .collect::<rusqlite::Result<_>>()
                    .unwrap()
            })
            .collect()
    }

    #[tokio::test]
    async fn delete_routes_commit_whole_operations_and_rollback_the_last_step() {
        let cases: &[(&str, &[&str], &str, &str)] = &[
            ("chats", &["chats", "messages"], "Delete chat", "
                INSERT INTO chats(id,title) VALUES (1,'one'),(2,'two');
                INSERT INTO messages(id,chat_id,role,content) VALUES (1,1,'user','old'),(2,2,'bot','keep');"),
            ("categories", &["categories","training_data"], "Delete category", "
                INSERT INTO categories(id,name) VALUES (1,'one'),(2,'two');
                INSERT INTO training_data(id,category_id,input,output_text) VALUES (1,1,'q1','a1'),(2,2,'q2','a2');"),
            ("vector_collections", &["vector_collections","vector_entries"], "Delete collection", "
                INSERT INTO vector_collections(id,name) VALUES (1,'one'),(2,'two');
                INSERT INTO vector_entries(id,collection_id,content) VALUES (1,1,'old'),(2,2,'keep');"),
            ("bots", &["bots","bot_runs","raw_data"], "Delete bot", "
                INSERT INTO bots(id,name,bot_type) VALUES (1,'one','processor'),(2,'two','processor');
                INSERT INTO bot_runs(id,bot_id,status) VALUES (1,1,'done'),(2,2,'done');
                INSERT INTO raw_data(id,bot_run_id,content,content_hash) VALUES (1,1,'old','a'),(2,2,'keep','b');"),
        ];
        for &(parent, tables, error, setup) in cases {
            for fail in [false, true] {
                let (directory, state) = AppState::for_tests(&[]);
                let mut expected = {
                    let s = state.read().await;
                    let conn = s.db.conn.lock().unwrap();
                    conn.execute_batch(setup).unwrap();
                    if fail {
                        conn.execute_batch(&format!(
                            "CREATE TEMP TRIGGER reject_last BEFORE DELETE ON {parent}
                            BEGIN SELECT RAISE(ABORT, 'forced final delete'); END"
                        ))
                        .unwrap();
                    }
                    snapshot(&conn, tables)
                };
                let request = State(state.clone());
                let result = match parent {
                    "chats" => delete_chat(request, Path(1))
                        .await
                        .map(|Json(r)| serde_json::json!({"success": r.success})),
                    "categories" => delete_category(request, Path(1)).await.map(|r| r.0),
                    "vector_collections" => delete_vector_collection(request, Path(1))
                        .await
                        .map(|r| r.0),
                    "bots" => crate::web::bots::routes::delete_bot(request, Path(1))
                        .await
                        .map(|r| r.0),
                    _ => unreachable!(),
                };
                if fail {
                    assert_eq!(
                        result,
                        Err((
                            StatusCode::INTERNAL_SERVER_ERROR,
                            format!("{error} error: forced final delete")
                        ))
                    );
                } else {
                    assert_eq!(result.unwrap(), serde_json::json!({"success":true}));
                    for (table, rows) in tables.iter().zip(&mut expected) {
                        if *table == "training_data" {
                            rows[0][1] = Value::Null;
                        } else {
                            rows.remove(0);
                        }
                    }
                }
                drop(state);
                let reopened = Connection::open(directory.path().join("airust.db")).unwrap();
                assert_eq!(
                    snapshot(&reopened, tables),
                    expected,
                    "{parent}, failure={fail}"
                );
            }
        }
    }
}

#[cfg(test)]
mod settings_transaction_tests {
    use super::*;
    use crate::web::{db::Database, state::AppState};
    use axum::{body::to_bytes, http::header, response::IntoResponse};
    use std::collections::BTreeMap;

    fn settings(db: &Database) -> BTreeMap<String, String> {
        db.get_all_settings().unwrap().into_iter().collect()
    }

    fn reject_write(db: &Database, count: usize) {
        db.conn
            .lock()
            .unwrap()
            .execute_batch(&format!(
                "CREATE TEMP TABLE setting_writes(n INTEGER);
             INSERT INTO setting_writes VALUES (0);
             CREATE TEMP TRIGGER reject_setting BEFORE INSERT ON settings BEGIN
                 UPDATE setting_writes SET n = n + 1;
                 SELECT CASE WHEN (SELECT n FROM setting_writes) = {count}
                     THEN RAISE(ABORT, 'forced setting write') END;
             END;"
            ))
            .unwrap();
    }

    #[tokio::test]
    async fn settings_requests_publish_every_change_or_none_after_reopen() {
        for fail in [false, true] {
            let (directory, state) = AppState::for_tests(&[]);
            let db = state.read().await.db.clone();
            let mut expected = settings(&db);
            let changes: HashMap<String, String> = (0..256)
                .map(|i| (format!("pref{i:03}"), format!("Grüße {i}")))
                .collect();
            if fail {
                reject_write(&db, changes.len());
            } else {
                expected.extend(changes.clone());
            }
            let result = update_settings(State(state.clone()), Json(changes)).await;
            if fail {
                assert_eq!(
                    result.unwrap_err(),
                    (
                        StatusCode::INTERNAL_SERVER_ERROR,
                        "Set setting error: forced setting write".into()
                    )
                );
            } else {
                let Json(reply) = result.unwrap();
                assert_eq!(reply.into_iter().collect::<BTreeMap<_, _>>(), expected);
            }
            drop(db);
            drop(state);
            let reopened =
                Database::open(directory.path().join("airust.db").to_str().unwrap()).unwrap();
            assert_eq!(settings(&reopened), expected);
        }
    }

    async fn settings_chat_response(state: SharedState) -> axum::response::Response {
        query(
            State(state),
            Json(QueryRequest {
                input: "/settings light red background".into(),
                add_context: false,
                chat_id: None,
            }),
        )
        .await
        .into_response()
    }

    #[tokio::test]
    async fn settings_chat_success_response_keeps_exact_json() {
        let (directory, state) = AppState::for_tests(&[]);
        let mut expected = settings(&state.read().await.db);
        expected.extend(
            [
                ("theme", "light"),
                ("dark.bg_color", "#e05566"),
                ("dark.bg_auto", "false"),
            ]
            .map(|(key, value)| (key.to_owned(), value.to_owned())),
        );

        let response = settings_chat_response(state).await;
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(response.headers()[header::CONTENT_TYPE], "application/json");
        let body = to_bytes(response.into_body(), 4096).await.unwrap();
        assert_eq!(
            body.as_ref(),
            br##"{"response":"Settings updated: Light theme, red","confidence":1.0,"agent":"tfidf, exact, fuzzy, context","settings_changed":[{"key":"theme","value":"light"},{"key":"dark.bg_color","value":"#e05566"},{"key":"dark.bg_auto","value":"false"}]}"##
        );

        let reopened =
            Database::open(directory.path().join("airust.db").to_str().unwrap()).unwrap();
        assert_eq!(settings(&reopened), expected);
    }

    #[tokio::test]
    async fn settings_chat_save_error_is_plaintext_and_rolls_back() {
        let (directory, state) = AppState::for_tests(&[]);
        let before = {
            let state = state.read().await;
            let before = settings(&state.db);
            assert_eq!(before["theme"], "dark");
            reject_write(&state.db, 2);
            before
        };

        let response = settings_chat_response(state).await;
        assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(
            response.headers()[header::CONTENT_TYPE],
            "text/plain; charset=utf-8"
        );
        let body = to_bytes(response.into_body(), 4096).await.unwrap();
        assert_eq!(body.as_ref(), b"Set setting error: forced setting write");

        let reopened =
            Database::open(directory.path().join("airust.db").to_str().unwrap()).unwrap();
        assert_eq!(settings(&reopened), before);
    }
}

#[cfg(test)]
mod tatoeba_tests {
    use super::*;
    use crate::web::state::AppState;
    use axum::{body::Body, extract::FromRequest, http::Request};

    async fn upload(
        state: &SharedState,
        data: &[u8],
    ) -> Result<Json<TatoebaImportResponse>, (StatusCode, String)> {
        let mut body = b"--fixture\r\nContent-Disposition: form-data; name=\"file\"; filename=\"pairs.tsv\"\r\nContent-Type: text/plain\r\n\r\n".to_vec();
        body.extend_from_slice(data);
        body.extend_from_slice(b"\r\n--fixture--\r\n");
        let request = Request::post("/api/import/tatoeba")
            .header("content-type", "multipart/form-data; boundary=fixture")
            .body(Body::from(body))
            .unwrap();
        import_tatoeba(
            State(state.clone()),
            Multipart::from_request(request, &()).await.unwrap(),
        )
        .await
    }

    #[tokio::test]
    async fn tatoeba_upload_keeps_column_and_error_order() {
        let (_directory, state) = AppState::for_tests(&[]);
        let Json(reply) = upload(&state, "\n # ignored\r\n 東京 \t Grüße \tunused\r\nshort\t\tignored\nq\tvalid\n\télève\tbonjour\nxx\t yy \t\tother\n".as_bytes()).await.unwrap();
        assert_eq!(
            serde_json::to_string(&reply).unwrap(),
            r#"{"success":true,"imported":3,"skipped":2,"total":3}"#
        );
        let rows = state
            .read()
            .await
            .db
            .training_data_in_insertion_order()
            .unwrap();
        let pairs = rows
            .iter()
            .map(|row| (row.input.as_str(), row.output_text.as_str()))
            .collect::<Vec<_>>();
        assert_eq!(
            pairs,
            [("東京", "Grüße"), ("élève", "bonjour"), ("xx", "yy")]
        );

        let mut data = b"invalid\n".repeat(200_000);
        let Json(reply) = upload(&state, &data).await.unwrap();
        assert_eq!(
            serde_json::to_string(&reply).unwrap(),
            r#"{"success":true,"imported":0,"skipped":200000,"total":3}"#
        );
        data.extend_from_slice(b"invalid\n");
        assert_eq!(
            upload(&state, &data).await.err().unwrap(),
            (
                StatusCode::PAYLOAD_TOO_LARGE,
                "Tatoeba rows exceeds 200000 entries".into()
            )
        );
        let len = data.len();
        data.push(0xff);
        assert_eq!(
            upload(&state, &data).await.err().unwrap(),
            (
                StatusCode::BAD_REQUEST,
                format!("Invalid UTF-8: invalid utf-8 sequence of 1 bytes from index {len}")
            )
        );
        assert_eq!(
            state
                .read()
                .await
                .db
                .training_data_in_insertion_order()
                .unwrap()
                .len(),
            3
        );
    }
}
