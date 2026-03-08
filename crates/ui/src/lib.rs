use flexed_app::{FlexedApp, Plugin};
use gpui::{
    div, prelude::*, App, Context, Entity, Global, IntoElement, Render,
    Window, WindowOptions,
};
use gpui_component::{dock::{DockArea, DockPlacement, PanelView}, Root};
use std::sync::Arc;

pub type PanelFactory =
    Box<dyn Fn(&mut Window, &mut App) -> Arc<dyn PanelView> + Send + Sync + 'static>;

pub struct UiRegistry {
    pub panels: Vec<(PanelFactory, DockPlacement)>,
}

impl Global for UiRegistry {}

impl UiRegistry {
    pub fn register_panel(
        cx: &mut App,
        factory: impl Fn(&mut Window, &mut App) -> Arc<dyn PanelView> + Send + Sync + 'static,
        placement: DockPlacement,
    ) {
        if !cx.has_global::<Self>() {
            cx.set_global(Self { panels: Vec::new() });
        }
        cx.update_global::<Self, _>(|registry, _| {
            registry.panels.push((Box::new(factory), placement));
        });
    }
}

pub struct FlexedRoot {
    dock_area: Entity<DockArea>,
}

impl Render for FlexedRoot {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .bg(gpui::rgb(0x1e1e2e))
            .child(self.dock_area.clone())
    }
}

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut FlexedApp) {
        gpui_component::init(app.cx);

        // Ensure registry exists
        if !app.cx.has_global::<UiRegistry>() {
            app.cx.set_global(UiRegistry { panels: Vec::new() });
        }

        app.cx
            .open_window(WindowOptions::default(), |window, cx| {
                let dock_area = cx.new(|cx| {
                    let mut area = DockArea::new("main-dock", None, window, cx);

                    // Add registered panels
                    let panels = cx.update_global::<UiRegistry, _>(|registry, _| {
                        std::mem::take(&mut registry.panels)
                    });

                    for (factory, placement) in panels {
                        let panel = factory(window, cx);
                        area.add_panel(panel, placement, None, window, cx);
                    }

                    area
                });

                cx.new(|cx| {
                    let content = cx.new(|_cx| FlexedRoot { dock_area });
                    Root::new(content, window, cx)
                })
            })
            .expect("Failed to open window");
    }
}
