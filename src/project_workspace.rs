use gpui::{
    App, AppContext, Bounds, Context, Entity, ParentElement, Render, SharedString, TitlebarOptions,
    Window, WindowBounds, WindowOptions, px, size,
};
use gpui_component::{
    Root,
    resizable::{h_resizable, resizable_panel, v_resizable},
};

use crate::{explorer_panel::ExplorerPanel, models::Project};

pub struct ProjectWorkspace {
    project: Project,
    explorer_panel: Entity<ExplorerPanel>, //TODO: Maybe more good ProjectToolPanel???
}

impl ProjectWorkspace {
    pub fn run(project: Project, cx: &mut App) {
        let bounds = Bounds::centered(None, size(px(800.0), px(800.0)), cx);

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
                    let view = ProjectWorkspace::view(project, cx);
                    cx.new(|cx| Root::new(view, window, cx))
                },
            )
        })
        .detach();
    }

    fn view(project: Project, cx: &mut App) -> Entity<ProjectWorkspace> {
        cx.new(|cx| Self::new(project, cx))
    }

    fn new(project: Project, cx: &mut Context<Self>) -> Self {
        ProjectWorkspace {
            project: project.clone(),
            explorer_panel: ExplorerPanel::view(project.clone(), cx),
        }
    }
}

impl Render for ProjectWorkspace {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl gpui::IntoElement {
        h_resizable("main")
            .child(
                resizable_panel()
                    .size(px(300.))
                    .size_range(px(200.)..px(500.))
                    .child(
                        v_resizable("sidebar")
                            // .with_state(&self.bottom_state.clone())
                            .child(
                                resizable_panel()
                                    .size(px(200.))
                                    .child(self.explorer_panel.clone()),
                            )
                            .child(resizable_panel().child("Outline")),
                    ),
            )
            .child(
                resizable_panel().child(
                    v_resizable("sidebar")
                        // .with_state(&self.bottom_state.clone())
                        .child(resizable_panel().size(px(200.)).child("Main"))
                        .child(resizable_panel().child("Main Outline")),
                ),
            )
    }
}
