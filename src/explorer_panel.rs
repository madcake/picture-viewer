use futures::{StreamExt, channel::mpsc};
use std::{cell::RefCell, collections::HashMap, fs, path::Path, vec};

use gpui::{App, AppContext, Context, Entity, ParentElement, Render, Styled, Task, px};
use gpui_component::{
    ActiveTheme, IconName, h_flex,
    list::ListItem,
    tree::{Tree, TreeItem, TreeState},
    v_flex,
};
use notify::Watcher;

use crate::models::{ProjectItem, ProjectItemType};
use crate::{models::Project, project_store::ExplorerViewpoint};

pub struct ExplorerPanel {
    project: Project,
    viewpoint: ExplorerViewpoint,
    items: Vec<ProjectItem>,
    tree_state: Entity<TreeState>,
    _tasks: Vec<Task<()>>,
}

//https://play.rust-lang.org/?version=stable&mode=debug&edition=2018&gist=7cccabd269fd1ee8f61ff23fd79117e7
#[derive(Debug)]
struct ProjectNode<'a> {
    pub item: ProjectItem,
    pub parent_id: Option<String>,
    /// Use a RefCell to a Node to allow the usage of `borrow_mut`
    /// even when the Node is immutable
    pub children: RefCell<Vec<&'a ProjectNode<'a>>>,
}

impl<'a> ProjectNode<'a> {
    fn build(items: Vec<ProjectItem>) -> Vec<TreeItem> {
        let mut nodes = vec![];
        for item in items {
            nodes.push(ProjectNode {
                item: item.clone(),
                parent_id: item.parent_id,
                children: RefCell::new(Vec::new()),
            });
        }
        let mut nodes_idx: HashMap<String, &ProjectNode> = HashMap::new();
        for node in nodes.iter() {
            // Reference to the node
            nodes_idx.insert(node.item.id.clone(), node);
        }

        // Store parent nodes and then push a reference of the child nodes
        let mut tree: Vec<&ProjectNode> = Vec::new();

        for (node_id, node_ref) in nodes_idx.iter() {
            // If node is a parent, store it directly on the tree
            if nodes_idx[node_id].parent_id == None {
                tree.push(node_ref);
            } else {
                // If node is a child, insert it into its parent childs' vector
                let parent: &ProjectNode = nodes_idx[&node_ref.parent_id.clone().unwrap()];
                // Even though parent is immutable, we borrow_mut from
                // the RefCell
                parent.children.borrow_mut().push(node_ref);
            }
        }
        // for parent in tree.iter() {
        //     parent.print_node(0);
        // }
        Self::build_tree(tree)
    }

    fn build_tree(tree: Vec<&ProjectNode<'_>>) -> Vec<TreeItem> {
        let mut result = vec![];
        let mut tree = tree.clone();
        tree.sort_by(|a, b| {
            (b.children.borrow().len() > 0)
                .cmp(&(a.children.borrow().len() > 0))
                .then(a.item.name.cmp(&b.item.name))
        });
        for node in tree {
            let children = node.children.borrow();

            let item = if children.len() > 0 {
                let leafs = children.to_owned();
                let children = Self::build_tree(leafs);
                TreeItem::new(node.item.clone().id, node.item.name.clone()).children(children)
            } else {
                TreeItem::new(node.item.clone().id, node.item.name.clone())
            };
            result.push(item);
        }
        result
    }

    pub fn _print_node(&self, depth: i64) {
        // Probably a bad way to indent based on the depth of the node
        let mut indent = String::from(" ");
        for _ in 0..depth {
            indent.push_str(" ");
        }

        println!("{}- id: {}, name: {}", indent, self.item.id, self.item.name);

        for child in self.children.borrow().iter() {
            child._print_node(depth + 1);
        }
    }
}

impl ExplorerPanel {
    pub fn view(project: Project, cx: &mut App) -> Entity<Self> {
        cx.new(|cx| Self::new(project, cx))
    }

    fn new(project: Project, cx: &mut Context<Self>) -> Self {
        let viewpoint = Self::load_viewpoint();
        let file_tree_state = cx.new(|cx| TreeState::new(cx));

        let tasks = vec![Self::observe_project_dir(project.clone(), cx)];

        let panel = ExplorerPanel {
            project: project.clone(),
            viewpoint: viewpoint,
            items: vec![],
            tree_state: file_tree_state,
            _tasks: tasks,
        };
        Self::update_tree(project.clone(), cx);
        panel
    }

    fn load_viewpoint() -> ExplorerViewpoint {
        ExplorerViewpoint::Project
    }

    fn observe_project_dir(project: Project, cx: &mut Context<Self>) -> Task<()> {
        cx.spawn(async move |panel, cx| {
            let (tx, mut rx) = mpsc::unbounded();

            let _watch_task = cx.background_executor().spawn({
                let project = project.clone();
                async move {
                    let mut watcher = notify::recommended_watcher(
                        move |result: notify::Result<notify::Event>| {
                            match tx.unbounded_send(result) {
                                Ok(_) => (),
                                Err(err) => println!("{:?}", err),
                            };
                        },
                    )
                    .expect("Create watcher error");
                    let err = watcher.watch(
                        Path::new(project.dir_path.as_str()),
                        notify::RecursiveMode::Recursive,
                    );

                    futures::future::pending::<()>().await;
                }
            });

            while let Some(_) = rx.next().await {
                let _ = panel.update(cx, |panel, cx| {
                    Self::update_tree(panel.project.clone(), cx);
                });
            }
        })
    }

    fn indexing(root: String, parent_id: Option<String>) -> Vec<ProjectItem> {
        // TODO: Out to libraries, repositories, coordinators or so
        let mut items = vec![];
        let Ok(entries) = fs::read_dir(root.clone()) else {
            return items;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let Some(location) = path.to_str() else {
                continue;
            };
            let Some(file_name) = path.file_name().and_then(|n| n.to_str()) else {
                continue;
            };

            let Ok(file_type) = entry.file_type() else {
                continue;
            };
            let id = path.to_str().unwrap_or("unknown").to_string();

            let item_type = match file_type {
                _ if file_type.is_dir() => ProjectItemType::Folder,
                _ if file_type.is_file() => ProjectItemType::File,
                _ => continue,
            };

            let item = ProjectItem {
                id: path.to_str().unwrap_or("unknown").to_string(),
                item_type: item_type,
                name: file_name.to_string(),
                file_location: Some(location.to_string()),
                parent_id: parent_id.clone(),
            };

            items.push(item.clone());
            match item.item_type {
                ProjectItemType::Folder => {
                    let children = Self::indexing(location.to_string(), Some(id));
                    items.extend(children);
                }
                ProjectItemType::File => (),
            }
        }
        items
    }

    fn update_tree(project: Project, cx: &mut Context<Self>) {
        let _ = cx
            .spawn(async move |entity, cx| {
                let items = Self::indexing(project.dir_path.clone(), None);
                let _ = entity.update(cx, |panel, cx| {
                    panel.items = items.clone();

                    let tree = ProjectNode::build(items);

                    panel.tree_state.update(cx, move |state, cx| {
                        state.set_items(tree, cx);
                        cx.notify();
                    })
                });
            })
            .detach();
    }
}

impl Render for ExplorerPanel {
    fn render(
        &mut self,
        _window: &mut gpui::Window,
        _cx: &mut Context<Self>,
    ) -> impl gpui::IntoElement {
        v_flex().w_full().child(
            Tree::new(&self.tree_state, |index, entry, _selected, _window, cx| {
                let item = entry.item();
                let icon = if !entry.is_folder() {
                    IconName::File
                } else if entry.is_expanded() {
                    IconName::FolderOpen
                } else {
                    IconName::Folder
                };

                ListItem::new(index)
                    .w_full()
                    .px_1()
                    .rounded(cx.theme().radius)
                    .pl(px(16.) * entry.depth() + px(12.))
                    .child(
                        h_flex()
                            .gap_1()
                            .text_size(px(13.0))
                            .child(icon)
                            .child(item.label.clone()),
                    )
                    .on_click({
                        let item = item.clone();
                        move |_, _window, _| {
                            println!("Clicked on item: {} ({})", item.label, item.id);
                        }
                    })
            })
            .w_full()
            .px(px(8.0))
            .py(px(8.0)),
        )
    }
}
