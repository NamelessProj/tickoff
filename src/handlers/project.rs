use slint::{ComponentHandle, Model, SharedString, Weak};

use crate::{App, Logic, ProjectSlint, Screen, class::Project, help, state::AppState, storage};

pub fn on_add(state: &AppState, app: &App) {
    let state = state.clone();
    let app_weak = app.as_weak();

    app.global::<Logic>()
        .on_add_project(move |title, description| {
            add(&state, &app_weak, title, description);
        });
}

pub fn on_edit(state: &AppState, app: &App) {
    let state = state.clone();
    let app_weak = app.as_weak();

    app.global::<Logic>()
        .on_edit_project(move |project_id, title, description| {
            edit(&state, &app_weak, project_id, title, description);
        });
}

pub fn on_delete(state: &AppState, app: &App) {
    let state = state.clone();
    let app_weak = app.as_weak();

    app.global::<Logic>().on_delete_project(move |project_id| {
        delete(&state, &app_weak, project_id);
    });
}

fn add(state: &AppState, app_weak: &Weak<App>, title: SharedString, description: SharedString) {
    let title = title.trim();
    let description = description.trim();

    if title.is_empty() {
        return;
    }

    let mut project_list = state.projects.borrow_mut();

    let project = Project {
        id: help::get_id(&project_list),
        title: title.to_string(),
        description: (!description.is_empty()).then(|| description.to_string()),
        count_check: 0,
        count_uncheck: 0,
    };

    let id = project.id;

    let item = ProjectSlint::from(&project);
    state.project_model.push(item.clone());
    project_list.push(project);
    super::save(&project_list, &state.todos.borrow(), id);
    drop(project_list);

    if let Some(app) = app_weak.upgrade() {
        app.global::<Logic>().set_current_project(item);
    }
}

fn edit(
    state: &AppState,
    app_weak: &Weak<App>,
    project_id: i32,
    title: SharedString,
    description: SharedString,
) {
    let title = title.trim();
    let description = description.trim();

    if title.is_empty() || project_id.is_negative() {
        return;
    }

    let mut project_list = state.projects.borrow_mut();

    let Some(project_index) = project_list.iter().position(|p| p.id == project_id as u32) else {
        return;
    };

    let project = &mut project_list[project_index];

    project.title = title.to_string();
    project.description = if description.is_empty() {
        None
    } else {
        Some(description.to_string())
    };

    let updated_project = ProjectSlint::from(&*project);

    let id = project_id as u32;

    state
        .project_model
        .set_row_data(project_index, updated_project.clone());

    super::save(&project_list, &state.todos.borrow(), id);

    if let Some(app) = app_weak.upgrade() {
        let logic = app.global::<Logic>();
        let current_project = logic.get_current_project();
        if current_project.id == updated_project.id {
            logic.set_current_project(updated_project);
        }
    }
}

fn delete(state: &AppState, app_weak: &Weak<App>, project_id: i32) {
    if project_id.is_negative() {
        return;
    }

    let project_id_u32 = project_id as u32;

    let mut todo_list = state.todos.borrow_mut();
    let mut project_list = state.projects.borrow_mut();
    if !project_list.iter().any(|p| p.id == project_id_u32) {
        return;
    }

    if let Err(e) = storage::delete_project(project_id_u32) {
        eprintln!("Could not delete the project file: {project_id}: {e}");
        return;
    }

    todo_list.retain(|t| t.project_id != project_id_u32);
    for i in (0..state.todo_model.row_count()).rev() {
        if let Some(todo) = state.todo_model.row_data(i)
            && todo.project_id == project_id
        {
            state.todo_model.remove(i);
        }
    }

    project_list.retain(|p| p.id != project_id_u32);
    for i in (0..state.project_model.row_count()).rev() {
        if let Some(project) = state.project_model.row_data(i)
            && project.id == project_id
        {
            state.project_model.remove(i);
        }
    }

    if let Some(app) = app_weak.upgrade() {
        let logic = app.global::<Logic>();

        if let Some(project) = state.project_model.row_data(0) {
            logic.set_current_project(project);
            logic.set_screen(Screen::Projects);
        } else {
            logic.set_screen(Screen::AddProject);
        }
    }
}
