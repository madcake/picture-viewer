use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
pub enum ProjectItemType {
    Folder,
    File,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
pub struct ProjectItem {
    pub id: String,
    pub item_type: ProjectItemType,
    pub name: String,
    pub file_location: Option<String>,
    pub parent_id: Option<String>,
}
