use flexed_app::{FlexedApp, Plugin};
use flexed_ui::UiRegistry;
use gpui::{
    div, prelude::*, App, Context, Entity, EventEmitter, FocusHandle, Focusable, IntoElement,
    Render, Window,
};
use gpui_component::dock::{DockPlacement, Panel, PanelEvent};
use gpui_component::input::{Input, InputState};
use std::sync::Arc;

pub struct EditorView {
    state: Entity<InputState>,
    focus_handle: FocusHandle,
}

impl EventEmitter<PanelEvent> for EditorView {}

impl Focusable for EditorView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for EditorView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(Input::new(&self.state).h_full())
    }
}

impl Panel for EditorView {
    fn panel_name(&self) -> &'static str {
        "Editor"
    }
}

pub struct EditorPlugin;

impl Plugin for EditorPlugin {
    fn build(&self, app: &mut FlexedApp) {
        UiRegistry::register_panel(
            app.cx,
            |window, cx| {
                let state = cx.new(|cx| {
                    InputState::new(window, cx)
                        .code_editor("rust")
                        .line_number(true)
                        .default_value("fn main() {\n    println!(\"Hello Flexed!\");\n}")
                });
                let focus_handle = cx.focus_handle();
                let view = cx.new(|_| EditorView {
                    state,
                    focus_handle,
                });
                Arc::new(view)
            },
            DockPlacement::Center,
        );
    }
}
