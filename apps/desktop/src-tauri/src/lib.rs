mod models;
mod intel;
mod plugins;
mod store;
mod transforms;

use std::sync::Mutex;

use models::*;
use store::Store;
use tauri::{AppHandle, Emitter, Manager, State};
use tokio::sync::mpsc;

struct AppState {
    store: Mutex<Store>,
}

#[tauri::command]
fn list_cases(state: State<AppState>) -> Result<Vec<InvestigationCase>, String> {
    state.store.lock().map_err(|e| e.to_string())?.list_cases().map_err(|e| e.to_string())
}

#[tauri::command]
fn create_case(title: String, state: State<AppState>) -> Result<InvestigationCase, String> {
    state.store.lock().map_err(|e| e.to_string())?.create_case(&title).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_case_graph(case_id: String, state: State<AppState>) -> Result<GraphPayload, String> {
    state.store.lock().map_err(|e| e.to_string())?.get_case_graph(&case_id).map_err(|e| e.to_string())
}

#[tauri::command]
fn list_feed_events(case_id: String, state: State<AppState>) -> Result<Vec<FeedEvent>, String> {
    state.store.lock().map_err(|e| e.to_string())?.list_feed_events(&case_id).map_err(|e| e.to_string())
}

#[tauri::command]
fn list_timeline_events(case_id: String, state: State<AppState>) -> Result<Vec<TimelineEvent>, String> {
    state.store.lock().map_err(|e| e.to_string())?.list_timeline_events(&case_id).map_err(|e| e.to_string())
}

#[tauri::command]
fn list_plugins(state: State<AppState>) -> Result<Vec<PluginManifest>, String> {
    state.store.lock().map_err(|e| e.to_string())?.list_plugins().map_err(|e| e.to_string())
}

#[tauri::command]
fn add_entity(input: NewEntity, state: State<AppState>) -> Result<Entity, String> {
    state.store.lock().map_err(|e| e.to_string())?.add_entity(input).map_err(|e| e.to_string())
}

#[tauri::command]
fn add_relationship(input: NewRelationship, state: State<AppState>) -> Result<Relationship, String> {
    state.store.lock().map_err(|e| e.to_string())?.add_relationship(input).map_err(|e| e.to_string())
}

#[tauri::command]
fn list_transforms() -> Vec<TransformDefinition> {
    transforms::definitions()
}

#[tauri::command]
async fn run_transform(
    app: AppHandle,
    case_id: String,
    entity_id: String,
    transform_id: String,
    state: State<'_, AppState>,
) -> Result<String, String> {
    let run_id = uuid::Uuid::new_v4().to_string();
    {
        let mut store = state.store.lock().map_err(|e| e.to_string())?;
        store.create_transform_run(&run_id, &case_id, &entity_id, &transform_id)
            .map_err(|e| e.to_string())?;
    }

    let entity = {
        let store = state.store.lock().map_err(|e| e.to_string())?;
        store.get_entity(&entity_id).map_err(|e| e.to_string())?
    };

    emit_progress(&app, &run_id, &transform_id, &entity_id, "running", 0.1, "queued local transform", "info");

    tokio::time::sleep(std::time::Duration::from_millis(350)).await;
    emit_progress(&app, &run_id, &transform_id, &entity_id, "running", 0.45, "deriving pivots and attribution", "info");

    let (tx, mut rx) = mpsc::unbounded_channel();
    let relay = app.clone();
    tokio::spawn(async move {
        while let Some(progress) = rx.recv().await {
            let _ = relay.emit("transform-progress", progress);
        }
    });
    let output = transforms::run(
        &transform_id,
        transforms::TransformInput {
            case_id: case_id.clone(),
            entities: vec![entity.clone()],
        },
        transforms::TransformContext {
            run_id: run_id.clone(),
            case_id: case_id.clone(),
            transform_id: transform_id.clone(),
            progress: tx,
        },
    )
    .await
    .map_err(|e| e.to_string())?;

    {
        let mut store = state.store.lock().map_err(|e| e.to_string())?;
        store.apply_transform_output(&case_id, &entity_id, &transform_id, output)
            .map_err(|e| e.to_string())?;
        store.complete_transform_run(&run_id).map_err(|e| e.to_string())?;
    }

    emit_progress(&app, &run_id, &transform_id, &entity_id, "completed", 1.0, "graph updated", "info");
    Ok(run_id)
}

#[tauri::command]
fn global_search(case_id: String, query: String, state: State<AppState>) -> Result<SearchResults, String> {
    state.store.lock().map_err(|e| e.to_string())?.search(&case_id, &query).map_err(|e| e.to_string())
}

#[tauri::command]
fn advanced_search(input: AdvancedSearchQuery, state: State<AppState>) -> Result<AdvancedSearchResults, String> {
    state.store.lock().map_err(|e| e.to_string())?.advanced_search(input).map_err(|e| e.to_string())
}

#[tauri::command]
fn ingest_evidence(input: EvidenceIngestRequest, state: State<AppState>) -> Result<EvidenceIngestResult, String> {
    state.store.lock().map_err(|e| e.to_string())?.ingest_evidence(input).map_err(|e| e.to_string())
}

#[tauri::command]
async fn ai_summarize(case_id: String, state: State<'_, AppState>) -> Result<AiInsight, String> {
    state.store.lock().map_err(|e| e.to_string())?.ai_insight(&case_id).map_err(|e| e.to_string())
}

#[tauri::command]
fn export_case(input: ExportRequest, state: State<AppState>) -> Result<ExportResult, String> {
    state.store.lock().map_err(|e| e.to_string())?.export_case(input).map_err(|e| e.to_string())
}

fn emit_progress(app: &AppHandle, run_id: &str, transform_id: &str, entity_id: &str, status: &str, progress: f64, message: &str, severity: &str) {
    let _ = app.emit(
        "transform-progress",
        TransformProgress {
            run_id: run_id.to_string(),
            transform_id: transform_id.to_string(),
            entity_id: entity_id.to_string(),
            status: status.to_string(),
            progress,
            message: message.to_string(),
            severity: severity.to_string(),
        },
    );
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_shell::init())
        .setup(|app| {
            let path = app.path().app_data_dir()?.join("signalforge.sqlite3");
            let store = Store::open(path)?;
            app.manage(AppState { store: Mutex::new(store) });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            list_cases,
            create_case,
            get_case_graph,
            list_feed_events,
            list_timeline_events,
            list_plugins,
            add_entity,
            add_relationship,
            list_transforms,
            run_transform,
            global_search,
            advanced_search,
            ingest_evidence,
            ai_summarize,
            export_case
        ])
        .run(tauri::generate_context!())
        .expect("error while running SignalForge");
}
