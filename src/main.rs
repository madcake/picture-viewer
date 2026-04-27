use gpui::{Application, Bounds, KeyBinding, actions, px, size};
use picture_viewer::{
    app_config_repository::AppConfigRepositoryState, app_state::AppState, home_screen::HomeScreen,
};

// pub struct HelloWorld {
//     new_window_handle: Rc<dyn Fn(&mut App)>,
// }

// impl Render for HelloWorld {
//     fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
//         div()
//             .v_flex()
//             .gap_2()
//             .size_full()
//             .items_center()
//             .justify_center()
//             .child("Hello, World!")
//             .child(Button::new("ok").primary().label("Let's Go!").on_click({
//                 let window_handler = self.new_window_handle.clone();
//                 move |_, _window, _cx| {
//                     _window.remove_window();
//                     window_handler(_cx)
//                 }
//             }))
//     }
// }

// struct HelloNewWindow;

// impl Render for HelloNewWindow {
//     fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
//         div()
//             .v_flex()
//             .gap_2()
//             .size_full()
//             .items_center()
//             .justify_center()
//             .child("Hello, I'm a new window!")
//     }
// }

actions!(select_gui, [Quit]);

fn quit(_: &Quit, cx: &mut gpui::App) {
    cx.quit();
}

fn main() {
    let app = Application::new().with_assets(gpui_component_assets::Assets);

    app.run(move |cx| {
        gpui_tokio_bridge::init(cx);
        gpui_component::init(cx);

        cx.on_action(quit);
        cx.bind_keys([KeyBinding::new("cmd-q", Quit, None)]);

        AppState::init(cx);
        AppConfigRepositoryState::init(cx);

        // TODO: Return it later:
        // let get_projects_task = AppConfigRepositoryState::repository(cx).get_all_projects("", cx);
        // let projects = cx.background_executor().block(get_projects_task);

        // let active_projects = projects
        //     .into_iter()
        //     .filter(|item| item.is_active)
        //     .collect::<Vec<Project>>();
        // let show_home_screen = active_projects.len() == 0;

        // active_projects.into_iter().for_each(|item| {
        //     ProjectWorkspace::run(item, cx);
        // });

        // if show_home_screen {
        let start_bounds = Bounds::centered(None, size(px(600.0), px(600.0)), cx);
        let _ = HomeScreen::run(start_bounds, cx);
        // }
        cx.activate(true);
    });
}
