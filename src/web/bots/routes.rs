use super::models::BotConfig;
use super::scheduler::BotScheduler;
use super::vectordb::VectorDB;
use crate::web::state::SharedState;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use serde::{Deserialize, Serialize};

#[derive(Serialize)]
pub struct BotResponse {
    pub id: i64,
    pub name: String,
    pub bot_type: String,
    pub config: BotConfig,
    pub enabled: bool,
    pub created_at: String,
    pub running: bool,
}

pub async fn list_bots(
    State(state): State<SharedState>,
) -> Result<Json<Vec<BotResponse>>, (StatusCode, String)> {
    let s = state.read().await;
    let bots =
        s.db.list_bots()
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    let running_ids = s.scheduler.running_bot_ids().await;
    let result: Vec<BotResponse> = bots
        .into_iter()
        .map(|b| BotResponse {
            running: running_ids.contains(&b.id),
            id: b.id,
            name: b.name,
            bot_type: b.bot_type,
            config: b.config,
            enabled: b.enabled,
            created_at: b.created_at,
        })
        .collect();
    Ok(Json(result))
}

#[derive(Deserialize)]
pub struct CreateBotRequest {
    pub name: String,
    pub bot_type: String,
    #[serde(default)]
    pub config: BotConfig,
}

#[derive(Serialize)]
pub struct CreateBotResponse {
    pub id: i64,
}

pub async fn create_bot(
    State(state): State<SharedState>,
    Json(req): Json<CreateBotRequest>,
) -> Result<Json<CreateBotResponse>, (StatusCode, String)> {
    let s = state.read().await;
    let id =
        s.db.create_bot(&req.name, &req.bot_type, &req.config)
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    Ok(Json(CreateBotResponse { id }))
}

pub async fn get_bot(
    State(state): State<SharedState>,
    Path(id): Path<i64>,
) -> Result<Json<BotResponse>, (StatusCode, String)> {
    let s = state.read().await;
    let bot =
        s.db.get_bot(id)
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?
            .ok_or((StatusCode::NOT_FOUND, "Bot not found".to_string()))?;
    let running = s.scheduler.is_running(id).await;
    Ok(Json(BotResponse {
        id: bot.id,
        name: bot.name,
        bot_type: bot.bot_type,
        config: bot.config,
        enabled: bot.enabled,
        created_at: bot.created_at,
        running,
    }))
}

#[derive(Deserialize)]
pub struct UpdateBotRequest {
    pub name: String,
    pub bot_type: String,
    #[serde(default)]
    pub config: BotConfig,
}

pub async fn update_bot(
    State(state): State<SharedState>,
    Path(id): Path<i64>,
    Json(req): Json<UpdateBotRequest>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let s = state.read().await;
    s.db.update_bot(id, &req.name, &req.bot_type, &req.config)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    Ok(Json(serde_json::json!({"success": true})))
}

pub async fn delete_bot(
    State(state): State<SharedState>,
    Path(id): Path<i64>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let s = state.read().await;
    s.db.delete_bot(id)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    Ok(Json(serde_json::json!({"success": true})))
}

pub async fn start_bot(
    State(state): State<SharedState>,
    Path(id): Path<i64>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let s = state.read().await;
    s.scheduler
        .start_bot(id)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    Ok(Json(serde_json::json!({"success": true})))
}

pub async fn stop_bot(
    State(state): State<SharedState>,
    Path(id): Path<i64>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let s = state.read().await;
    s.scheduler
        .stop_bot(id)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    Ok(Json(serde_json::json!({"success": true})))
}

pub async fn get_bot_runs(
    State(state): State<SharedState>,
    Path(id): Path<i64>,
) -> Result<Json<Vec<super::models::BotRun>>, (StatusCode, String)> {
    let s = state.read().await;
    let mut runs =
        s.db.get_bot_runs(id)
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    for run in &mut runs {
        if let Some(error) = &mut run.error_msg {
            *error = BotScheduler::run_error_diagnostic(error);
        }
    }
    Ok(Json(runs))
}

pub async fn get_run_data(
    State(state): State<SharedState>,
    Path((_bot_id, run_id)): Path<(i64, i64)>,
) -> Result<Json<Vec<super::models::RawData>>, (StatusCode, String)> {
    let s = state.read().await;
    let data =
        s.db.get_raw_data_by_run_id(run_id)
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    Ok(Json(data))
}

pub async fn get_pending_data(
    State(state): State<SharedState>,
) -> Result<Json<Vec<super::models::RawData>>, (StatusCode, String)> {
    let s = state.read().await;
    let data =
        s.db.get_pending_raw_data()
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    Ok(Json(data))
}

pub async fn approve_data(
    State(state): State<SharedState>,
    Path(id): Path<i64>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let s = state.read().await;
    s.db.approve_raw_data(id)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    Ok(Json(serde_json::json!({"success": true})))
}

pub async fn reject_data(
    State(state): State<SharedState>,
    Path(id): Path<i64>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let s = state.read().await;
    s.db.reject_raw_data(id)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    Ok(Json(serde_json::json!({"success": true})))
}

pub async fn approve_all_data(
    State(state): State<SharedState>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let s = state.read().await;
    let count =
        s.db.approve_all_raw_data()
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    Ok(Json(
        serde_json::json!({"success": true, "approved": count}),
    ))
}

pub async fn get_approved_data(
    State(state): State<SharedState>,
) -> Result<Json<Vec<super::models::ApprovedData>>, (StatusCode, String)> {
    let s = state.read().await;
    let data =
        s.db.get_approved_data()
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    Ok(Json(data))
}

pub async fn add_to_kb(
    State(state): State<SharedState>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let mut s = state.write().await;
    let unadded =
        s.db.get_unadded_approved_data()
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;

    let mut added = 0;
    let mut failure = None;
    for item in unadded {
        match s.db.store_approved_in_training(item) {
            Ok(Some(example)) => {
                s.knowledge_base.push_example(example);
                added += 1;
            }
            Ok(None) => {}
            Err(error) => {
                failure = Some(error);
                break;
            }
        }
    }

    s.train_from_knowledge();
    if let Some(error) = failure {
        return Err((StatusCode::INTERNAL_SERVER_ERROR, error));
    }

    Ok(Json(
        serde_json::json!({"success": true, "added": added, "total": s.knowledge_base.get_examples().len()}),
    ))
}

pub async fn vector_stats(
    State(state): State<SharedState>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let s = state.read().await;
    let (total, terms) =
        s.db.get_vector_stats()
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    Ok(Json(serde_json::json!({"vectors": total, "terms": terms})))
}

pub async fn rebuild_vectors(
    State(state): State<SharedState>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let s = state.read().await;
    let db = s.db.clone();
    drop(s);
    let (docs, vectors) = tokio::task::spawn_blocking(move || VectorDB::rebuild_all(&db))
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Task error: {}", e),
            )
        })?
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    Ok(Json(
        serde_json::json!({"success": true, "documents": docs, "vectors": vectors}),
    ))
}

#[derive(Deserialize)]
pub struct SearchRequest {
    pub query: String,
    #[serde(default = "default_top_k")]
    pub top_k: usize,
}

fn default_top_k() -> usize {
    5
}

pub async fn search_vectors(
    State(state): State<SharedState>,
    Json(req): Json<SearchRequest>,
) -> Result<Json<Vec<super::vectordb::SearchResult>>, (StatusCode, String)> {
    let s = state.read().await;
    let db = s.db.clone();
    drop(s);
    let results = tokio::task::spawn_blocking(move || VectorDB::search(&db, &req.query, req.top_k))
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Task error: {}", e),
            )
        })?
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    Ok(Json(results))
}

#[cfg(test)]
mod add_to_kb_tests {
    use super::add_to_kb;
    use crate::web::state::AppState;
    use axum::extract::State;

    #[tokio::test]
    async fn stale_approval_and_restart_preserve_a_single_complete_example() {
        let (directory, state) = AppState::for_tests(&[]);
        let db = state.read().await.db.clone();
        let url = "https://example.test/Größe";
        let id = db
            .insert_approved_data(None, "Für wen?", "Für alle.", 0.75, Some(url))
            .unwrap();
        let stale = db.get_unadded_approved_data().unwrap().pop().unwrap();
        let axum::Json(reply) = add_to_kb(State(state.clone())).await.unwrap();
        assert_eq!(reply["added"], 1);
        assert!(db.store_approved_in_training(stale).unwrap().is_none());
        let meta = serde_json::json!({"approved_data_id": id, "source_url": url});
        {
            let state = state.read().await;
            let example = state.knowledge_base.get_examples().last().unwrap();
            assert_eq!(example.metadata.as_ref(), Some(&meta));
            assert_eq!(example.input, "Für wen?");
            assert_eq!(example.output.to_string(), "Für alle.");
            assert_eq!(example.weight.to_bits(), 0.75_f32.to_bits());
        }
        drop(state);
        drop(db);
        let reopened =
            crate::web::db::Database::open(directory.path().join("airust.db").to_str().unwrap())
                .unwrap();
        assert!(reopened.get_unadded_approved_data().unwrap().is_empty());
        let rows = reopened.training_data_in_insertion_order().unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].input, "Für wen?");
        assert_eq!(rows[0].metadata.as_ref(), Some(&meta));
    }

    #[tokio::test]
    async fn a_failed_mark_leaves_the_item_out_and_retrains_on_the_kept_knowledge() {
        let (directory, state) = AppState::for_tests(&["Wie funktioniert Ownership?"]);
        let path = directory.path().join("airust.db");
        let db = state.read().await.db.clone();
        let inputs: Vec<String> = (0..4).map(|n| format!("Frage {n} zur Größe")).collect();
        let ids: Vec<i64> = inputs
            .iter()
            .enumerate()
            .map(|(n, input)| {
                db.insert_approved_data(None, input, &format!("Antwort {n}"), 1.0, None)
                    .unwrap()
            })
            .collect();
        rusqlite::Connection::open(&path)
            .unwrap()
            .execute_batch(&format!(
                "CREATE TRIGGER fail_mark BEFORE UPDATE OF added_to_kb ON approved_data \
                 WHEN NEW.id = {} BEGIN SELECT RAISE(ABORT, 'injected'); END;",
                ids[2]
            ))
            .unwrap();
        let (status, message) = add_to_kb(State(state.clone())).await.unwrap_err();
        assert_eq!(status, axum::http::StatusCode::INTERNAL_SERVER_ERROR);
        assert!(message.contains("injected"), "{message}");
        let s = state.read().await;
        let marked: Vec<String> = db
            .get_approved_data()
            .unwrap()
            .into_iter()
            .filter(|item| item.added_to_kb)
            .map(|item| item.input)
            .collect();
        let known: Vec<&str> = s
            .knowledge_base
            .get_examples()
            .iter()
            .map(|example| example.input.as_str())
            .collect();
        let queries = s.probe_queries(&inputs);
        let failed_item_absent = !known.contains(&inputs[2].as_str());
        let marks_match = inputs
            .iter()
            .all(|input| known.contains(&input.as_str()) == marked.contains(input));
        let agents_match = s.answers(&queries) == s.retrained_answers(&queries);
        assert!(
            failed_item_absent && marks_match && agents_match,
            "failed_item_absent={failed_item_absent}, marks_match={marks_match}, agents_match={agents_match}, marked={marked:?}, known={known:?}"
        );
        let stored: Vec<(String, Option<serde_json::Value>)> = db
            .training_data_in_insertion_order()
            .unwrap()
            .into_iter()
            .map(|row| (row.input, row.metadata))
            .collect();
        let kept: Vec<(String, Option<serde_json::Value>)> = (0..2)
            .map(|n| {
                (
                    inputs[n].clone(),
                    Some(serde_json::json!({"approved_data_id": ids[n], "source_url": null})),
                )
            })
            .collect();
        assert_eq!(
            stored, kept,
            "only the kept prefix is stored, with its origin"
        );
        drop(s);

        rusqlite::Connection::open(&path)
            .unwrap()
            .execute_batch("DROP TRIGGER fail_mark")
            .unwrap();
        let axum::Json(reply) = add_to_kb(State(state.clone())).await.unwrap();
        assert_eq!(reply["added"], 2);
        let s = state.read().await;
        let stored: Vec<String> = db
            .training_data_in_insertion_order()
            .unwrap()
            .into_iter()
            .map(|row| row.input)
            .collect();
        assert_eq!(stored, inputs, "a retry stores every item exactly once");
        let known = s
            .knowledge_base
            .get_examples()
            .iter()
            .filter(|example| inputs.contains(&example.input))
            .count();
        assert_eq!(known, inputs.len());
        assert!(db.get_unadded_approved_data().unwrap().is_empty());
        let queries = s.probe_queries(&inputs);
        assert_eq!(s.answers(&queries), s.retrained_answers(&queries));
    }

    #[tokio::test]
    async fn a_failed_store_rolls_back_the_mark_of_that_item() {
        let (directory, state) = AppState::for_tests(&["Wie funktioniert Ownership?"]);
        let path = directory.path().join("airust.db");
        let db = state.read().await.db.clone();
        let inputs: Vec<String> = (0..3).map(|n| format!("Frage {n} zur Größe")).collect();
        for (n, input) in inputs.iter().enumerate() {
            db.insert_approved_data(None, input, &format!("Antwort {n}"), 1.0, None)
                .unwrap();
        }
        rusqlite::Connection::open(&path)
            .unwrap()
            .execute_batch(&format!(
                "CREATE TRIGGER fail_store BEFORE INSERT ON training_data \
                 WHEN NEW.input = '{}' BEGIN SELECT RAISE(ABORT, 'injected'); END;",
                inputs[1]
            ))
            .unwrap();
        let (status, message) = add_to_kb(State(state.clone())).await.unwrap_err();
        assert_eq!(status, axum::http::StatusCode::INTERNAL_SERVER_ERROR);
        assert!(message.contains("injected"), "{message}");
        let marked: Vec<String> = db
            .get_approved_data()
            .unwrap()
            .into_iter()
            .filter(|item| item.added_to_kb)
            .map(|item| item.input)
            .collect();
        let stored: Vec<String> = db
            .training_data_in_insertion_order()
            .unwrap()
            .into_iter()
            .map(|row| row.input)
            .collect();
        let s = state.read().await;
        let known: Vec<&str> = s
            .knowledge_base
            .get_examples()
            .iter()
            .map(|example| example.input.as_str())
            .filter(|input| inputs.iter().any(|item| item == input))
            .collect();
        assert_eq!(marked, [inputs[0].clone()]);
        assert_eq!(stored, [inputs[0].clone()]);
        assert_eq!(known, [inputs[0].as_str()]);
        let queries = s.probe_queries(&inputs);
        assert_eq!(s.answers(&queries), s.retrained_answers(&queries));
    }
}
