use flexed_app::FlexedApp;
use flexed_editor::EditorPlugin;
use flexed_file_explorer::FileExplorerPlugin;
use flexed_plugin_api::PluginApiPlugin;
use flexed_ui::UiPlugin;
use gpui::{App, Application};
use std::env;

fn main() {
    let cwd = env::current_dir().expect("Failed to get current directory");
    Application::new().run(|cx: &mut App| {
        FlexedApp::new(cx)
            .add_plugin(PluginApiPlugin)
            .add_plugin(EditorPlugin)
            .add_plugin(FileExplorerPlugin { root: cwd })
            .add_plugin(UiPlugin)
            .run();
    });
}
