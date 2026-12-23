use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{Error, ErrorKind, Result},
    path::PathBuf,
};

use crate::{
    class::{Todo, TodoProject},
    constant,
};

const EXT_TEMP: &str = "tmp";
const EXT_JSON: &str = "json";
const SUFFIX_BROKEN: &str = "json.broken";
const PROJECTS_FOLDER: &str = "projects";

/// What one project file looks like on disk.
#[derive(Deserialize)]
struct ProjectFile {
    project: TodoProject,
    todos: Vec<Todo>,
}

/// Same shape, but borrows the data so saving doesn't clone anything.
#[derive(Serialize)]
struct ProjectFileRef<'a> {
    project: &'a TodoProject,
    todos: Vec<&'a Todo>,
}

fn projects_dir() -> Result<PathBuf> {
    let dirs = directories::ProjectDirs::from("", constant::APP_ORGANIZATION, constant::APP_NAME)
        .ok_or_else(|| Error::new(ErrorKind::NotFound, "no home directory"))?;
    let dir = dirs.data_dir().join(PROJECTS_FOLDER);
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

fn project_path(id: u32) -> Result<PathBuf> {
    Ok(projects_dir()?.join(format!("project-{id}.{EXT_JSON}")))
}

pub fn load_all() -> Result<(Vec<TodoProject>, Vec<Todo>)> {
    let mut projects = Vec::new();
    let mut todos = Vec::new();

    for entry in fs::read_dir(projects_dir()?)? {
        let path = entry?.path();
        if path.extension().and_then(|e| e.to_str()) != Some(EXT_JSON) {
            continue; // Skip .tmp and .broken files
        }

        let text = fs::read_to_string(&path)?;

        match serde_json::from_str::<ProjectFile>(&text) {
            Ok(file) => {
                projects.push(file.project);
                todos.extend(file.todos);
            }
            Err(e) => {
                eprintln!("Skipping {}: {e}", path.display());
                fs::rename(&path, path.with_extension(SUFFIX_BROKEN))?;
            }
        }
    }

    // Sorting for better UI
    projects.sort_by_key(|p| p.id);
    todos.sort_by_key(|t| (t.project_id, t.id));

    Ok((projects, todos))
}

pub fn save_project(projects: &[TodoProject], todos: &[Todo], project_id: u32) -> Result<()> {
    let Some(project) = projects.iter().find(|p| p.id == project_id) else {
        return Err(Error::new(ErrorKind::NotFound, "unknown project"));
    };

    let file = ProjectFileRef {
        project,
        todos: todos
            .iter()
            .filter(|t| t.project_id == project_id)
            .collect(),
    };

    let path = project_path(project_id)?;
    let tmp = path.with_extension(EXT_TEMP);

    // Write a temp file, then swap it in, so crash can't leave half a file
    fs::write(&tmp, serde_json::to_string_pretty(&file)?)?;
    fs::rename(tmp, path)
}

pub fn delete_project(project_id: u32) -> Result<()> {
    match fs::remove_file(project_path(project_id)?) {
        Err(e) if e.kind() != ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}
