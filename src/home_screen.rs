use gpui::{
    App, AppContext, Bounds, Context, Entity, IntoElement, ParentElement, PathPromptOptions, Pixels, Render, SharedString, Styled, Subscription, TitlebarOptions, Window, WindowBounds, WindowOptions, div, px
};
use gpui_component::{
    ActiveTheme, Icon, IconName, IndexPath, Root, Sizable, WindowExt, button::{Button, ButtonVariants}, h_flex, input::{Input, InputEvent, InputState}, list::{List, ListDelegate, ListEvent, ListItem, ListState}, neutral_500, notification::Notification, v_flex
};

use crate::{
    app_config_repository::{AppConfigEvent, AppConfigRepository, AppConfigRepositoryState},
    app_store::Project,
};

pub struct HomeScreen {
    _subscriptions: Vec<Subscription>,
    projects: Entity<ListState<RecentProjectsDelegate>>,
    projects_text_filter: Entity<InputState>,
}

impl HomeScreen {
    pub fn run(
        bounds: Bounds<Pixels>,
        cx: &mut App,
    ) -> Result<gpui::WindowHandle<Root>, anyhow::Error> {
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some(SharedString::from("Welcome to PictureViewer")),
                    ..Default::default() // appears_transparent: true,
                                         // traffic_light_position: Some(gpui::point(px(9.0), px(9.0))),
                }),
                kind: gpui::WindowKind::Normal,
                ..Default::default()
            },
            |window, cx| {
                let view = cx.new(|cx| HomeScreen::new(window, cx));
                cx.new(|cx| Root::new(view, window, cx))
            },
        )
    }
}

impl HomeScreen {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let app_config_repository = AppConfigRepositoryState::entity(cx);
        let projects_delegate = RecentProjectsDelegate::new();
        let projects = cx.new(|cx| ListState::new(projects_delegate, window, cx));
        let projects_text_filter =
            cx.new(|cx| InputState::new(window, cx).placeholder("Search project..."));

        let subscriptions = vec![
            cx.subscribe_in(&app_config_repository, window, Self::refresh_projects_list),
            cx.subscribe_in(&projects_text_filter, window, Self::filter_projects),
            cx.subscribe(&projects, Self::select_project),
        ];

        let mut screen = HomeScreen {
            projects: projects,
            projects_text_filter: projects_text_filter,
            _subscriptions: subscriptions,
        };
        screen.refresh_projects_list(
            &app_config_repository,
            &AppConfigEvent::UpdateProject,
            window,
            cx,
        );
        screen
    }
}

impl HomeScreen {
    fn select_project(
        &mut self,
        _: Entity<ListState<RecentProjectsDelegate>>,
        event: &ListEvent,
        _cx: &mut Context<HomeScreen>,
    ) {
        match event {
            ListEvent::Confirm(ix) => {
                // TODO: Open project.
                println!("List Confirmed: {:?}", ix);
            }
            _ => (),
        }
    }

    fn filter_projects(
        &mut self,
        _state: &Entity<InputState>,
        event: &InputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let app_config = AppConfigRepositoryState::entity(cx);

        match event {
            InputEvent::Change => {
                self.refresh_projects_list(&app_config, &AppConfigEvent::UpdateProject, window, cx)
            }
            InputEvent::PressEnter { secondary } => {
                println!("Search input Pressed Enter. Secondary is : {}", secondary)
            }
            InputEvent::Focus => println!("Search input changed Focused"),
            InputEvent::Blur => println!("Search input changed Blured"),
        };
    }

    fn refresh_projects_list(
        &mut self,
        app_config: &Entity<AppConfigRepositoryState>,
        _evt: &AppConfigEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let query = self.projects_text_filter.read(cx).value();
        let list_state = self.projects.clone();
        let task = app_config.get_all_projects(query.as_str(), cx);

        cx.spawn(async move |_, cx| {
            let items = task.await;

            list_state.update(cx, move |list, cx| {
                list.delegate_mut().items(items);
                cx.notify();
            })
        })
        .detach();
    }
}

impl Render for HomeScreen {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dialog_layer = Root::render_dialog_layer(window, cx);
        v_flex()
            // .track_focus(&self.focus_handle)
            // .on_action(cx.listener(Self::selected_company))
            .size_full()
            .child(
                h_flex()
                    .p(px(8.))
                    .border_1()
                    .border_color(cx.theme().border)
                    .rounded(cx.theme().radius)
                    .w_full()
                    .gap_2()
                    .child(
                        div().flex_1().child(
                            Input::new(&self.projects_text_filter)
                                .cleanable(true)
                                .prefix(Icon::new(IconName::Search).small())
                                .bordered(false)
                                .focus_bordered(false),
                        ),
                    )
                    .child(
                        Button::new("new_project")
                            .label("New Project")
                            .on_click(cx.listener(|_view, _evt, window, cx| {
                                window.open_dialog(cx, |dialog, _, _| {
                                    dialog
                                        .title("Open Project")
                                        .child(
                                            v_flex().child(
                                                h_flex()
                                                    .child(div().w_24().child("Name"))
                                                    .child(div().flex_1().child("Project Name")),
                                            )
                                            .child(
                                                h_flex()
                                                    .child(div().w_24().child("Location"))
                                                    .child(div().flex_1().child(
                                                        Button::new("project-location")
                                                        .label("Project Location")
                                                        .on_click(|_evt, window, cx| {
                                                            window.push_notification(Notification::info("Opening file dialog..."), cx);
                                                            
                                                            cx.spawn(async move |cx| {
                                                                let receiver = cx.update(|cx| {
                                                                    cx.prompt_for_paths(PathPromptOptions {
                                                                        files: false,
                                                                        directories: true,
                                                                        multiple: false,
                                                                        prompt: None,
                                                                    })
                                                                });
                                                            
                                                                if let Ok(receiver) = receiver {
                                                                    if let Ok(Ok(Some(paths))) = receiver.await {
                                                                        if let Some(path) = paths.first() {
                                                                            let path = path.clone();
                                                                            println!("Selected path: {:?}", path);
                                                                            // view.update(cx, |view, cx| {
                                                                            //     view.pending_notifications.push(
                                                                            //         Notification::success(format!("Selected: {}", path.display()))
                                                                            //     );
                                                                            //     cx.notify();
                                                                            // }).ok();
                                                                        }
                                                                    }
                                                                }
                                                            }).detach();
                                                        })
                                                    )
                                                ),
                                            ),
                                        )
                                        // v_flex().gap_3().child("Please enter your details:"), // .child(Input::new(&input)),
                                        // )
                                        .footer(|_, _, _, _| {
                                            vec![
                                                Button::new("ok").primary().label("Ok").on_click(
                                                    |_, window, cx| {
                                                        window.close_dialog(cx);
                                                    },
                                                ),
                                                Button::new("cancel").label("Cancel").on_click(
                                                    |_, window, cx| {
                                                        window.close_dialog(cx);
                                                    },
                                                ),
                                            ]
                                        })
                                })
                                // let task = AppConfigRepositoryState::repository(cx).add_project(
                                //     "/home/madcake/store".to_string(),
                                //     "Test 1".to_string(),
                                //     cx,
                                // );
                                // cx.spawn(async move |_, _| task.await).detach();
                            })),
                    )
                    .child(
                        Button::new("open_project")
                            .label("Open")
                            .on_click(cx.listener(|_, _, _, cx| {
                                let task = AppConfigRepositoryState::repository(cx).add_project(
                                    "/home/madcake/data".to_string(),
                                    "Test 2".to_string(),
                                    cx,
                                );
                                cx.spawn(async move |_, _| task.await).detach();
                            })),
                    ),
            )
            .child(List::new(&self.projects).flex_1().w_full())
            .children(dialog_layer)
    }
}

struct RecentProjectsDelegate {
    items: Vec<Project>,
    selected_index: Option<IndexPath>,
}

impl RecentProjectsDelegate {
    fn new() -> Self {
        RecentProjectsDelegate {
            items: vec![],
            selected_index: None,
        }
    }

    fn items(&mut self, items: Vec<Project>) {
        self.items = items;
    }
}

impl ListDelegate for RecentProjectsDelegate {
    type Item = ListItem;

    fn items_count(&self, _section: usize, _cx: &App) -> usize {
        self.items.len()
    }

    fn render_item(
        &mut self,
        ix: IndexPath,
        _window: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) -> Option<Self::Item> {
        self.items.get(ix.row).map(|item| {
            ListItem::new(ix)
                .child(
                    h_flex()
                        .gap_4()
                        .w_full()
                        .child(
                            v_flex()
                                .flex_1()
                                .child(div().child(item.name.clone()))
                                .child(
                                    div()
                                        .text_color(cx.theme().muted_foreground)
                                        .child(item.dir_path.clone()),
                                ),
                        )
                        .child(
                            Button::new("remove_project")
                                .ghost()
                                .icon(
                                    Icon::new(IconName::Close)
                                        .text_color(neutral_500())
                                        .size_6(),
                                )
                                .on_click({
                                    let project_id = item.id.clone();

                                    cx.listener(move |_, _, _, cx| {
                                        let task = AppConfigRepositoryState::repository(cx)
                                            .remove_project(project_id.clone(), cx);
                                        cx.spawn(async move |_, _| task.await).detach();
                                    })
                                }),
                        ),
                )
                .selected(Some(ix) == self.selected_index)
        })
    }

    fn set_selected_index(
        &mut self,
        ix: Option<IndexPath>,
        _window: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) {
        self.selected_index = ix;
        cx.notify();
    }
}
