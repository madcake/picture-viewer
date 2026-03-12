use gpui::{
    App, AppContext, Bounds, Entity, ParentElement, PathPromptOptions, Render, SharedString,
    Styled, TitlebarOptions, Window, WindowBounds, WindowOptions, div, px, size,
};
use gpui_component::{
    Icon, IconName, Root,
    button::{Button, ButtonVariants},
    h_flex,
    input::{Input, InputState},
    neutral_500, v_flex,
};

pub struct NewProjectScreen {
    name: Entity<InputState>,
    localtion: Entity<InputState>,
}

impl NewProjectScreen {
    pub fn run(cx: &mut App) -> Result<gpui::WindowHandle<Root>, anyhow::Error> {
        let bounds = Bounds::centered(None, size(px(600.0), px(200.0)), cx);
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
                let view = NewProjectScreen::view(window, cx);
                cx.new(|cx| Root::new(view, window, cx))
            },
        )
    }
    pub fn view(window: &mut Window, cx: &mut App) -> Entity<NewProjectScreen> {
        cx.new(|cx| Self::new(window, cx))
    }

    fn new(window: &mut Window, cx: &mut App) -> Self {
        let name_input_state = cx.new(|cx| InputState::new(window, cx).placeholder("Project Name"));
        let location_input_name =
            cx.new(|cx| InputState::new(window, cx).placeholder("Project Localtion"));
        NewProjectScreen {
            name: name_input_state,
            localtion: location_input_name,
        }
    }
}

impl Render for NewProjectScreen {
    fn render(
        &mut self,
        _window: &mut Window,
        _cx: &mut gpui::Context<Self>,
    ) -> impl gpui::IntoElement {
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
                                    .on_click(|_, _, cx| {
                                        println!("Show select location dialog");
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
                                                    }
                                                }
                                            }
                                        })
                                        .detach();
                                    }),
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
                            .on_click(|_, window, _cx| {
                                window.remove_window();
                            }),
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
