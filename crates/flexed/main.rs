use flexed_app::FlexedApp;
use flexed_editor::EditorPlugin;
use flexed_ui::UiPlugin;
use gpui::{App, Application};

fn main() {
    Application::new().run(|cx: &mut App| {
        FlexedApp::new(cx)
            .add_plugin(EditorPlugin)
            .add_plugin(UiPlugin)
            .run();
    });
}
