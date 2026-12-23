use crate::{
    App,
    class::{Todo, TodoProject},
    state::AppState,
    storage,
};

mod project;
mod todo;

pub fn register_all(state: &AppState, app: &App) {
    // Project
    project::on_add(state, app);
    project::on_edit(state, app);
    project::on_delete(state, app);

    // Todo
    todo::on_add(state, app);
    todo::on_edit(state, app);
    todo::on_toggle(state, app);
    todo::on_delete(state, app);
}

/// Saves one project and logs failures instead of crashing the UI.
fn save(projects: &[TodoProject], todos: &[Todo], project_id: u32) {
    if let Err(e) = storage::save_project(projects, todos, project_id) {
        eprintln!("Could not save project {project_id}: {e}");
    }
}
