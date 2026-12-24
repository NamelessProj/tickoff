use slint::{ComponentHandle, Model, SharedString, Weak};

use crate::{App, Logic, ProjectSlint, TodoSlint, class::Todo, help, state::AppState};

pub fn on_add(state: &AppState, app: &App) {
    let state = state.clone();
    let app_weak = app.as_weak();

    app.global::<Logic>()
        .on_add_todo(move |project_id, title, description| {
            add(&state, &app_weak, project_id, title, description);
        });
}

pub fn on_edit(state: &AppState, app: &App) {
    let state = state.clone();

    app.global::<Logic>()
        .on_edit_todo(move |todo_id, title, description| {
            edit(&state, todo_id, title, description);
        });
}

pub fn on_toggle(state: &AppState, app: &App) {
    let state = state.clone();
    let app_weak = app.as_weak();

    app.global::<Logic>().on_toggle_todo(move |todo_id| {
        toggle(&state, &app_weak, todo_id);
    });
}

pub fn on_delete(state: &AppState, app: &App) {
    let state = state.clone();
    let app_weak = app.as_weak();

    app.global::<Logic>().on_delete_todo(move |todo_id| {
        delete(&state, &app_weak, todo_id);
    });
}

fn add(
    state: &AppState,
    app_weak: &Weak<App>,
    project_id: i32,
    title: SharedString,
    description: SharedString,
) {
    let title = title.trim();
    let description = description.trim();

    if title.is_empty() {
        return;
    }

    let mut todo_list = state.todos.borrow_mut();
    let mut project_list = state.projects.borrow_mut();

    let Some(project_index) = project_list.iter().position(|p| p.id == project_id as u32) else {
        return;
    };

    {
        let project = &mut project_list[project_index];
        project.count_uncheck = project.count_uncheck.saturating_add(1);
    }

    let project = project_list[project_index].clone();

    let todo = Todo {
        id: help::get_id(&todo_list),
        project_id: project_id as u32,
        title: title.to_string(),
        description: (!description.is_empty()).then(|| description.to_string()),
        done: false,
    };

    state
        .project_model
        .set_row_data(project_index, ProjectSlint::from(&project));
    state.todo_model.push(TodoSlint::from(&todo));
    todo_list.push(todo);

    super::save(&project_list, &todo_list, project_id as u32);

    if let Some(app) = app_weak.upgrade() {
        app.global::<Logic>()
            .set_current_project(ProjectSlint::from(&project));
    }
}

fn edit(state: &AppState, todo_id: i32, title: SharedString, description: SharedString) {
    let title = title.trim();
    let description = description.trim();

    if title.is_empty() {
        return;
    }

    let mut todo_list = state.todos.borrow_mut();
    let project_list = state.projects.borrow();

    let Some(todo_index) = todo_list.iter().position(|t| t.id == todo_id as u32) else {
        return;
    };

    let todo = &mut todo_list[todo_index];

    if !project_list.iter().any(|p| p.id == todo.project_id) {
        return;
    }

    todo.title = title.to_string();
    todo.description = if description.is_empty() {
        None
    } else {
        Some(description.to_string())
    };

    state
        .todo_model
        .set_row_data(todo_index, TodoSlint::from(&*todo));

    let project_id = todo.project_id;
    super::save(&project_list, &todo_list, project_id);
}

fn toggle(state: &AppState, app_weak: &Weak<App>, todo_id: i32) {
    let mut todo_list = state.todos.borrow_mut();
    let mut project_list = state.projects.borrow_mut();

    let Some(todo_index) = todo_list.iter().position(|t| t.id as i32 == todo_id) else {
        return;
    };

    let project_id = todo_list[todo_index].project_id;

    let Some(project_index) = project_list.iter().position(|p| p.id == project_id) else {
        return;
    };

    let done = {
        let todo = &mut todo_list[todo_index];
        todo.done = !todo.done;
        state
            .todo_model
            .set_row_data(todo_index, TodoSlint::from(&*todo));
        todo.done
    };

    {
        let project = &mut project_list[project_index];
        if done {
            project.count_check = project.count_check.saturating_add(1);
            project.count_uncheck = project.count_uncheck.saturating_sub(1);
        } else {
            project.count_check = project.count_check.saturating_sub(1);
            project.count_uncheck = project.count_uncheck.saturating_add(1);
        }
    }

    let project = project_list[project_index].clone();

    state
        .project_model
        .set_row_data(project_index, ProjectSlint::from(&project));

    super::save(&project_list, &todo_list, project_id);

    if let Some(app) = app_weak.upgrade() {
        app.global::<Logic>()
            .set_current_project(ProjectSlint::from(&project));
    }
}

fn delete(state: &AppState, app_weak: &Weak<App>, todo_id: i32) {
    if todo_id.is_negative() {
        return;
    }

    let mut todo_list = state.todos.borrow_mut();
    let mut project_list = state.projects.borrow_mut();

    let Some(todo_index) = todo_list.iter().position(|t| t.id == todo_id as u32) else {
        return;
    };
    let project_id = todo_list[todo_index].project_id;

    let Some(project_index) = project_list.iter().position(|p| p.id == project_id) else {
        return;
    };

    let todo = todo_list.remove(todo_index);
    state.todo_model.remove(todo_index);

    let project = &mut project_list[project_index];
    if todo.done {
        project.count_check = project.count_check.saturating_sub(1);
    } else {
        project.count_uncheck = project.count_uncheck.saturating_sub(1);
    }

    let updated_project = ProjectSlint::from(&*project);
    state
        .project_model
        .set_row_data(project_index, updated_project.clone());

    super::save(&project_list, &todo_list, project_id);

    if let Some(app) = app_weak.upgrade() {
        let logic = app.global::<Logic>();

        if logic.get_current_project().id as u32 == project_id {
            logic.set_current_project(updated_project);
        }
    }
}
