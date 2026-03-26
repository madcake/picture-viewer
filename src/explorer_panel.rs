use futures::{StreamExt, channel::mpsc};
use std::{fs, path::Path};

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

impl ExplorerPanel {
    pub fn view(project: Project, cx: &mut App) -> Entity<Self> {
        cx.new(|cx| Self::new(project, cx))
    }

    fn new(project: Project, cx: &mut Context<Self>) -> Self {
        println!("Run panel");
        let viewpoint = Self::load_viewpoint();

        let tasks = vec![cx.spawn({
            let project = project.clone();

            async move |panel, cx| {
                let (tx, mut rx) = mpsc::unbounded();

                let watch_task = cx.background_executor().spawn({
                    let project = project.clone();
                    async move {
                        println!("Get watcher");
                        let mut watcher = notify::recommended_watcher(
                            move |result: notify::Result<notify::Event>| {
                                println!("Event: {:?}", result);
                                match tx.unbounded_send(result) {
                                    Ok(_) => (),
                                    Err(err) => println!("{:?}", err),
                                };
                            },
                        )
                        .expect("Create watcher error");
                        println!("Start watch {}", project.dir_path);
                        let err = watcher.watch(
                            Path::new(project.dir_path.as_str()),
                            notify::RecursiveMode::Recursive,
                        );

                        println!("End watcher, {:?}", err);
                        futures::future::pending::<()>().await;
                    }
                });

                println!("Listen changes");

                // let _ = cx.spawn({
                //     let _watch_task = watch_task;
                //     async move |cx| {
                //         while let Some(_) = rx.next().await {
                //             println!("Get changes");

                //             let items = Self::indexing(project.dir_path.clone());
                //             let _ = panel.update(cx, |panel, cx| {
                //                 panel.items = items.clone();
                //                 let mut tree_items = vec![];

                //                 for item in items {
                //                     if item.parent_item_id == project.dir_path {
                //                         tree_items.push(TreeItem::new(item.id, item.name));
                //                     }
                //                 }
                //                 panel.tree_state.update(cx, move |state, cx| {
                //                     println!("Update Tree!");
                //                     state.set_items(tree_items, cx);
                //                     cx.notify();
                //                 })
                //             });
                //         }
                //     }
                // });

                println!("Listen changes");

                while let Some(_) = rx.next().await {
                    println!("Get changes");

                    let items = Self::indexing(project.dir_path.clone());
                    println!("{:?}", items);
                    let _ = panel.update(cx, |panel, cx| {
                        panel.items = items.clone();
                        let mut tree_items = vec![];

                        for item in items {
                            // if item.parent_item_id == project.dir_path {
                            tree_items.push(TreeItem::new(item.id, item.name));
                            // }
                        }
                        panel.tree_state.update(cx, move |state, cx| {
                            println!("Update Tree!");
                            state.set_items(tree_items, cx);
                            cx.notify();
                        })
                    });
                }

                // cx.background_executor()
                //     .spawn({
                //         let project = project.clone();
                //         async move {
                //             let _watch_task = watch_task;

                //             println!("Listen changes");

                //             while let Some(_) = rx.next().await {
                //                 println!("Get changes");

                //                 let items = Self::indexing(project.dir_path.clone());
                //                 println!("{:?}", items);
                //             }
                //         }
                //     })
                //     .detach();
            }
        })];

        let file_tree_state = cx.new(|cx| TreeState::new(cx));
        println!("Prepared panel");
        return ExplorerPanel {
            project: project,
            viewpoint: viewpoint,
            items: vec![],
            tree_state: file_tree_state,
            _tasks: tasks,
        };
    }

    fn load_viewpoint() -> ExplorerViewpoint {
        ExplorerViewpoint::Project
    }

    fn indexing(root: String) -> Vec<ProjectItem> {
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
                parent_item_id: root.clone(),
            };

            items.push(item.clone());
            match item.item_type {
                ProjectItemType::Folder => {
                    let children = Self::indexing(location.to_string());
                    items.extend(children);
                }
                ProjectItemType::File => (),
            }
        }
        items
    }
}

impl Render for ExplorerPanel {
    fn render(
        &mut self,
        window: &mut gpui::Window,
        cx: &mut Context<Self>,
    ) -> impl gpui::IntoElement {
        v_flex().w_full().child(
            Tree::new(&self.tree_state, |index, entry, selected, window, cx| {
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
                    .rounded(cx.theme().radius)
                    .px_3()
                    .pl(px(16.) * entry.depth() + px(12.))
                    .child(h_flex().gap_2().child(icon).child(item.label.clone()))
                    .on_click({
                        let item = item.clone();
                        move |_, _window, _| {
                            println!("Clicked on item: {} ({})", item.label, item.id);
                        }
                    })
            })
            .w_full(),
        )
    }
}
