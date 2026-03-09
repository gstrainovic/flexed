use flexed_app::{FlexedApp, Plugin};
use flexed_editor::EditorPlugin;
use flexed_file_explorer::FileExplorerPlugin;
use flexed_plugin_api::{InMemoryPluginApi, PluginApiPlugin};
use flexed_ui::UiPlugin;
use gpui::{App, Application};
use std::env;
use std::fs;
use std::path::Path;
use std::process::Command;
use std::sync::Arc;
use std::time::Duration;

struct DebugPlugin;

impl Plugin for DebugPlugin {
    fn build(&self, app: &mut FlexedApp) {
        let api = InMemoryPluginApi::get_api(app.cx);
        api.add_command(
            "debug.screenshot",
            Arc::new(|| {
                Command::new("gnome-screenshot")
                    .arg("-w")
                    .arg("-f")
                    .arg("screenshot_ui.png")
                    .spawn()
                    .expect("Failed to take screenshot");
            }),
        );

        // Timer to check for .screenshot_trigger file
        app.cx.spawn(|mut cx| async move {
            loop {
                cx.background_executor().timer(Duration::from_millis(500)).await;
                if Path::new(".screenshot_trigger").exists() {
                    let _ = fs::remove_file(".screenshot_trigger");
                    cx.update(|cx| {
                        InMemoryPluginApi::get_api(cx).invoke("debug.screenshot");
                    })
                    .ok();
                }
            }
        })
        .detach();
    }
}

fn main() {
    let cwd = env::current_dir().expect("Failed to get current directory");
    Application::new().run(|cx: &mut App| {
        FlexedApp::new(cx)
            .add_plugin(PluginApiPlugin)
            .add_plugin(EditorPlugin)
            .add_plugin(FileExplorerPlugin { root: cwd })
            .add_plugin(UiPlugin)
            .add_plugin(DebugPlugin)
            .run();
    });
}
