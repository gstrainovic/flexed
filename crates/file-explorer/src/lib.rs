use anyhow::Result;
use flexed_app::{FlexedApp, Plugin};
use flexed_ui::UiRegistry;
use gpui::{
    div, prelude::*, App, Context, Entity, EventEmitter, FocusHandle, Focusable, IntoElement,
    Render, Window,
};
use gpui_component::dock::{DockPlacement, Panel, PanelEvent};
use std::path::{Path, PathBuf};
use std::sync::Arc;

pub struct DirEntry {
    pub name: String,
    pub path: PathBuf,
    pub is_dir: bool,
}

pub fn list_dir_entries(path: &Path) -> Result<Vec<DirEntry>> {
    let mut entries: Vec<DirEntry> = std::fs::read_dir(path)?
        .filter_map(|e| e.ok())
        .filter(|e| !e.file_name().to_string_lossy().starts_with('.'))
        .map(|e| DirEntry {
            name: e.file_name().to_string_lossy().into_owned(),
            path: e.path(),
            is_dir: e.path().is_dir(),
        })
        .collect();

    entries.sort_by(|a, b| b.is_dir.cmp(&a.is_dir).then(a.name.cmp(&b.name)));

    Ok(entries)
}

pub struct FileExplorerView {
    #[allow(dead_code)]
    root: PathBuf,
    entries: Vec<DirEntry>,
    focus_handle: FocusHandle,
}

impl FileExplorerView {
    pub fn new(root: PathBuf, cx: &mut App) -> Self {
        let entries = list_dir_entries(&root).unwrap_or_default();
        Self {
            root,
            entries,
            focus_handle: cx.focus_handle(),
        }
    }
}

impl EventEmitter<PanelEvent> for FileExplorerView {}

impl Focusable for FileExplorerView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for FileExplorerView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .bg(gpui::rgb(0x181825))
            .p_2()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .children(self.entries.iter().map(|entry| {
                        div().child(format!(
                            "{} {}",
                            if entry.is_dir { "📁" } else { "📄" },
                            entry.name
                        ))
                    })),
            )
    }
}

impl Panel for FileExplorerView {
    fn panel_name(&self) -> &'static str {
        "File Explorer"
    }
}

pub struct FileExplorerPlugin {
    pub root: PathBuf,
}

impl Plugin for FileExplorerPlugin {
    fn build(&self, app: &mut FlexedApp) {
        let root = self.root.clone();
        UiRegistry::register_panel(
            app.cx,
            move |_, cx| {
                let view = cx.new(|cx| FileExplorerView::new(root.clone(), cx));
                Arc::new(view)
            },
            DockPlacement::Left,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn root_path_entries_are_sorted() {
        let entries = list_dir_entries(Path::new(".")).unwrap();
        // Dirs before files
        let first_file_idx = entries.iter().position(|e| !e.is_dir);
        let last_dir_idx = entries.iter().rposition(|e| e.is_dir);
        if let (Some(f), Some(d)) = (first_file_idx, last_dir_idx) {
            assert!(d < f, "Dirs must come before files");
        }
    }
}
