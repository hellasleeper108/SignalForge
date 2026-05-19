mod models;
mod store;
mod transforms;

use std::sync::Mutex;

use models::*;
use store::Store;
use tauri::{AppHandle, Emitter, Manager, State};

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

    emit_progress(&app, &run_id, &transform_id, &entity_id, "running", 0.1, "queued local transform");

    tokio::time::sleep(std::time::Duration::from_millis(350)).await;
    emit_progress(&app, &run_id, &transform_id, &entity_id, "running", 0.45, "deriving pivots and attribution");

    let output = transforms::run_local(&transform_id, &entity).map_err(|e| e.to_string())?;

    {
        let mut store = state.store.lock().map_err(|e| e.to_string())?;
        store.apply_transform_output(&case_id, &entity_id, &transform_id, output)
            .map_err(|e| e.to_string())?;
        store.complete_transform_run(&run_id).map_err(|e| e.to_string())?;
    }

    emit_progress(&app, &run_id, &transform_id, &entity_id, "completed", 1.0, "graph updated");
    Ok(run_id)
}

#[tauri::command]
fn global_search(case_id: String, query: String, state: State<AppState>) -> Result<SearchResults, String> {
    state.store.lock().map_err(|e| e.to_string())?.search(&case_id, &query).map_err(|e| e.to_string())
}

#[tauri::command]
async fn ai_summarize(case_id: String, state: State<'_, AppState>) -> Result<String, String> {
    let graph = state.store.lock().map_err(|e| e.to_string())?.get_case_graph(&case_id).map_err(|e| e.to_string())?;
    let dense = graph.entities.iter().filter(|e| e.confidence > 0.72).count();
    let summary = format!(
        "Local analytic summary: {} contains {} entities, {} relationships, and {} evidence items. Highest-signal pivots are domains, infrastructure nodes, and accounts with repeated tags. Suggested next action: run local DNS and username transforms on high-confidence nodes, then review timeline clustering.",
        graph.case_data.title,
        graph.entities.len(),
        graph.relationships.len(),
        graph.evidence.len()
    );
    let suffix = format!(" Confidence-weighted entity count: {dense}.");
    Ok(format!("{summary}{suffix}"))
}

fn emit_progress(app: &AppHandle, run_id: &str, transform_id: &str, entity_id: &str, status: &str, progress: f64, message: &str) {
    let _ = app.emit(
        "transform-progress",
        TransformProgress {
            run_id: run_id.to_string(),
            transform_id: transform_id.to_string(),
            entity_id: entity_id.to_string(),
            status: status.to_string(),
            progress,
            message: message.to_string(),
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
            add_entity,
            add_relationship,
            list_transforms,
            run_transform,
            global_search,
            ai_summarize
        ])
        .run(tauri::generate_context!())
        .expect("error while running SignalForge");
}
