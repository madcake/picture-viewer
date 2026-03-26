use std::{fs, path::Path};

use gpui::{
    AnyWindowHandle, App, AppContext, Bounds, Context, Entity, ParentElement, PathPromptOptions,
    Render, SharedString, Styled, Subscription, TitlebarOptions, Window, WindowBounds,
    WindowOptions, div, px, size,
};
use gpui_component::{
    Icon, IconName, Root,
    button::{Button, ButtonVariants},
    h_flex,
    input::{Input, InputEvent, InputState},
    neutral_500, v_flex,
};

use crate::{
    app_config_repository::{AppConfigRepository, AppConfigRepositoryState},
    models::Project,
    project_workspace::ProjectWorkspace,
};

pub struct NewProjectScreen {
    name: Entity<InputState>,
    localtion: Entity<InputState>,
    parent_window: Option<AnyWindowHandle>,
    selected_location: Option<SharedString>,
    _subscribtions: Vec<Subscription>,
}

impl NewProjectScreen {
    pub fn run(parent_window: Option<AnyWindowHandle>, cx: &mut App) {
        let bounds = Bounds::centered(None, size(px(600.0), px(200.0)), cx);

        cx.spawn(async move |cx| {
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    titlebar: Some(TitlebarOptions {
                        title: Some(SharedString::from("Create Project")),
                        ..Default::default()
                    }),
                    kind: gpui::WindowKind::Normal,
                    ..Default::default()
                },
                |window, cx| {
                    let view = NewProjectScreen::view(parent_window, window, cx);
                    cx.new(|cx| Root::new(view, window, cx))
                },
            )
        })
        .detach();
    }

    pub fn view(
        parent_window: Option<AnyWindowHandle>,
        window: &mut Window,
        cx: &mut App,
    ) -> Entity<NewProjectScreen> {
        cx.new(|cx| Self::new(parent_window, window, cx))
    }

    fn new(
        parent_window: Option<AnyWindowHandle>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let default_project_name = cx
            .background_executor()
            .block(AppConfigRepositoryState::repository(cx).get_next_project_name(cx));
        let name_input_state = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Project Name")
                .default_value(default_project_name)
        });
        let location_input_state =
            cx.new(|cx| InputState::new(window, cx).placeholder("Project Localtion"));

        let subscribtions = vec![cx.subscribe_in(
            &location_input_state,
            window,
            |screen, _, evt: &InputEvent, _, _| match evt {
                InputEvent::Change => screen.selected_location = None,
                InputEvent::PressEnter { secondary: _ } => screen.selected_location = None,
                _ => (),
            },
        )];

        NewProjectScreen {
            name: name_input_state,
            localtion: location_input_state,
            parent_window: parent_window,
            selected_location: None,
            _subscribtions: subscribtions,
        }
    }

    fn close_parent(&self, cx: &mut App) {
        if let Some(parent_window) = self.parent_window {
            cx.spawn(async move |cx| {
                cx.update(|cx| {
                    if let Some(handle) = cx
                        .windows()
                        .iter()
                        .find(|item| item.window_id() == parent_window.window_id())
                    {
                        let _ = handle.update(cx, |_, window, _| {
                            window.remove_window();
                        });
                    }
                })
            })
            .detach();
        }
    }

    fn on_create_project(&self, window: &mut Window, cx: &mut App) {
        println!("On create project");
        let name = self.name.read(cx).value().to_string();
        let location = self.localtion.read(cx).value().to_string();

        if name.is_empty() {
            panic!("Name is empty")
        }

        if location.is_empty() {
            panic!("Location is empty!")
        }
        println!("On create project: check path");
        let path = Path::new(location.as_str());
        if !path.exists() {
            fs::create_dir_all(path).expect("Cant't create project path");
        }
        println!("Path is ok");
        let task = AppConfigRepositoryState::repository(cx).add_project(
            location.clone(),
            name.clone(),
            cx,
        );
        println!("Create project save task");

        let _ = cx.background_executor().spawn(task).detach();

        println!("Project saved");
        self.close_parent(cx);
        window.remove_window();
        println!("Run workspaces");
        ProjectWorkspace::run(Project::new(location, name), cx);
    }

    fn on_select_path(&mut self, cx: &mut Context<Self>) {
        cx.spawn(async move |screen, cx| {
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
                        let path = path.to_str().unwrap_or("~/").to_string();
                        let path = SharedString::from(path);
                        let _ = screen.update(cx, move |screen, cx| {
                            screen.selected_location = Some(path);
                            cx.notify();
                        });
                    }
                }
            }
        })
        .detach();
    }
}

impl Render for NewProjectScreen {
    fn render(
        &mut self,
        window: &mut Window,
        cx: &mut gpui::Context<Self>,
    ) -> impl gpui::IntoElement {
        if let Some(selected_location) = self.selected_location.clone() {
            self.localtion.update(cx, |state, cx| {
                state.set_value(selected_location, window, cx);
            });
            self.selected_location = None
        }
        v_flex()
            .size_full()
            .px_4()
            .pb_4()
            .gap_3()
            .child("Create a new project from folder.")
            .child(
                h_flex()
                    .w_full()
                    .child(div().w_24().child("Name"))
                    .child(div().flex_1().child(Input::new(&self.name).w_full())),
            )
            .child(
                h_flex()
                    .w_full()
                    .child(div().w_24().child("Location"))
                    .child(
                        div().flex_1().child(
                            Input::new(&self.localtion).w_full().suffix(
                                Button::new("select-location")
                                    .ghost()
                                    .icon(
                                        Icon::new(IconName::Folder)
                                            .text_color(neutral_500())
                                            .size_6(),
                                    )
                                    .on_click(cx.listener(|screen, _, _, cx| {
                                        screen.on_select_path(cx);
                                    })),
                            ),
                        ),
                    ),
            )
            .child(
                h_flex()
                    .justify_end()
                    .absolute()
                    .content_end()
                    .bottom_4()
                    .right_4()
                    .gap_3()
                    .child(
                        Button::new("ok")
                            .primary()
                            .label("Ok")
                            .on_click(cx.listener(|screen, _, window, cx| {
                                screen.on_create_project(window, cx);
                            })),
                    )
                    .child(
                        Button::new("cancel")
                            .label("Cancel")
                            .on_click(|_, window, _cx| {
                                window.remove_window();
                            }),
                    ),
            )
    }
}
