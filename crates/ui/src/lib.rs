use flexed_app::{FlexedApp, Plugin};
use gpui::{Context, IntoElement, Render, Window, WindowOptions, div, prelude::*};
use gpui_component::Root;

struct FlexedRoot;

impl Render for FlexedRoot {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().size_full().bg(gpui::rgb(0x1e1e2e))
    }
}

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut FlexedApp) {
        gpui_component::init(app.cx);

        app.cx
            .open_window(WindowOptions::default(), |window, cx| {
                cx.new(|cx| {
                    let content = cx.new(|_cx| FlexedRoot);
                    Root::new(content, window, cx)
                })
            })
            .expect("Failed to open window");
    }
}
