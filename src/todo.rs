#[derive(Debug, Clone)]
pub struct Todo {
    pub id: u32,
    pub title: String,
    pub description: Option<String>,
    pub done: bool,
}