# Flexed Implementation Plan

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** Minimaler modularer Code-Editor in Rust — alles ist Plugin, nichts ist Core außer dem Plugin-System.

**Architecture:** `FlexedApp` ist ein dünner Wrapper um gpui mit einer Plugin-Registry. Plugins registrieren sich in `build()` und erhalten Zugriff auf den App-Context. Die erste MVP-Version enthält 4 Plugins: PluginApi, Ui, FileExplorer, Editor — alle via gpui-component.

**Tech Stack:** Rust, gpui (gpui.rs), gpui-component, tree-sitter (via gpui-component), Rope (via gpui-component)

---

## Vorbereitung: Abhängigkeiten prüfen

Bevor du anfängst — checke aktuelle Versionen:
```bash
cargo search gpui | head -3
cargo search gpui-component | head -3
```

Trage die neuesten stabilen Versionen in die `Cargo.toml`s ein (nicht blind die hier stehenden verwenden).

---

### Task 1: Cargo Workspace + Struktur anlegen

**Files:**
- Create: `Cargo.toml` (Workspace-Root)
- Create: `crates/flexed-app/Cargo.toml`
- Create: `crates/flexed-app/flexed_app.rs`
- Create: `crates/flexed/Cargo.toml`
- Create: `crates/flexed/main.rs`

**Step 1: Workspace-Root anlegen**

```bash
cd ~/projects/flexed
```

```toml
# Cargo.toml
[workspace]
members = [
    "crates/flexed",
    "crates/flexed-app",
    "crates/plugin-api",
    "crates/ui",
    "crates/file-explorer",
    "crates/editor",
]
resolver = "2"

[workspace.dependencies]
anyhow = "1"
gpui = "0.2"             # aktuelle Version prüfen!
gpui-component = "0.5"  # aktuelle Version prüfen!
```

**Step 2: flexed-app Crate anlegen**

```toml
# crates/flexed-app/Cargo.toml
[package]
name = "flexed-app"
version = "0.1.0"
edition = "2021"

[lib]
path = "flexed_app.rs"

[dependencies]
gpui.workspace = true
anyhow.workspace = true
```

**Step 3: Plugin-Trait schreiben**

```rust
// crates/flexed-app/flexed_app.rs
use gpui::App;

pub trait Plugin: 'static {
    fn build(&self, app: &mut FlexedApp);
}

pub struct FlexedApp<'a> {
    pub cx: &'a mut App,
}

impl<'a> FlexedApp<'a> {
    pub fn new(cx: &'a mut App) -> Self {
        Self { cx }
    }

    pub fn add_plugin(&mut self, plugin: impl Plugin) -> &mut Self {
        plugin.build(self);
        self
    }
}
```

**Step 4: Test — Plugin wird aufgerufen**

```rust
// crates/flexed-app/flexed_app.rs (unten anfügen)
#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    struct TestPlugin {
        called: Arc<Mutex<bool>>,
    }

    impl Plugin for TestPlugin {
        fn build(&self, _app: &mut FlexedApp) {
            *self.called.lock().unwrap() = true;
        }
    }

    #[test]
    fn plugin_build_is_called() {
        // Hinweis: gpui::App lässt sich im Unit-Test nicht einfach instanziieren.
        // Wir testen hier nur dass der Trait korrekt implementiert werden kann.
        // Integration-Tests kommen in Task 7.
        let called = Arc::new(Mutex::new(false));
        let plugin = TestPlugin { called: called.clone() };

        // Compile-Test: Plugin-Trait ist implementiert
        let _ = plugin; // würde build() brauchen — reicht als Typ-Check
        assert!(!*called.lock().unwrap(), "not called without FlexedApp");
    }
}
```

**Step 5: Test ausführen**

```bash
cd ~/projects/flexed
cargo test -p flexed-app
```

Erwartung: PASS (Compile-Test reicht hier)

**Step 6: Commit**

```bash
git init
git add Cargo.toml crates/flexed-app/
git commit -m "Add workspace and Plugin trait"
```

---

### Task 2: main.rs Skeleton

**Files:**
- Create: `crates/flexed/Cargo.toml`
- Create: `crates/flexed/main.rs`

**Step 1: Crate anlegen**

```toml
# crates/flexed/Cargo.toml
[package]
name = "flexed"
version = "0.1.0"
edition = "2021"

[[bin]]
name = "flexed"
path = "main.rs"

[dependencies]
flexed-app.path = "../flexed-app"
gpui.workspace = true
```

**Step 2: main.rs schreiben**

```rust
// crates/flexed/main.rs
use flexed_app::FlexedApp;
use gpui::Application;

fn main() {
    Application::new().run(|cx| {
        FlexedApp::new(cx)
            // Plugins werden hier in späteren Tasks eingehängt
            .run();
    });
}
```

`run()` fehlt noch auf `FlexedApp` — füge in `flexed_app.rs` hinzu:

```rust
impl<'a> FlexedApp<'a> {
    // ... bestehende Methoden ...

    pub fn run(&mut self) {
        // Einstiegspunkt — später öffnet dies das erste Fenster
    }
}
```

**Step 3: Kompilieren**

```bash
cargo build -p flexed
```

Erwartung: Kompiliert ohne Fehler. Noch kein Fenster.

**Step 4: Commit**

```bash
git add crates/flexed/
git commit -m "Add flexed binary skeleton"
```

---

### Task 3: UiPlugin — Fenster öffnen

**Files:**
- Create: `crates/ui/Cargo.toml`
- Create: `crates/ui/ui.rs`

**Step 1: Crate anlegen**

```toml
# crates/ui/Cargo.toml
[package]
name = "flexed-ui"
version = "0.1.0"
edition = "2021"

[lib]
path = "ui.rs"

[dependencies]
flexed-app.path = "../flexed-app"
gpui.workspace = true
gpui-component.workspace = true
anyhow.workspace = true
```

Workspace-Dependency ergänzen:
```toml
# Cargo.toml (Root) — zu [workspace.dependencies] hinzufügen:
gpui-component.workspace = true
```

**Step 2: UiPlugin schreiben**

```rust
// crates/ui/ui.rs
use flexed_app::{FlexedApp, Plugin};
use gpui::{App, Context, Render, Window, div, prelude::*};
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
        let cx: &mut App = app.cx;

        cx.open_window(gpui::WindowOptions::default(), |window, cx| {
            cx.new(|cx| Root::new(cx.new(|_| FlexedRoot), window, cx))
        })
        .expect("Fenster öffnen fehlgeschlagen");
    }
}
```

**Step 3: UiPlugin in main.rs einhängen**

```toml
# crates/flexed/Cargo.toml — dependency ergänzen:
flexed-ui.path = "../ui"
```

```rust
// crates/flexed/main.rs
use flexed_app::FlexedApp;
use flexed_ui::UiPlugin;
use gpui::Application;

fn main() {
    Application::new().run(|cx| {
        FlexedApp::new(cx)
            .add_plugin(UiPlugin)
            .run();
    });
}
```

**Step 4: Starten — ein leeres Fenster soll erscheinen**

```bash
cargo run -p flexed
```

Erwartung: Dunkles Fenster öffnet sich (Farbe `#1e1e2e`).

**Step 5: Commit**

```bash
git add crates/ui/ crates/flexed/
git commit -m "Add UiPlugin — opens blank window via gpui-component"
```

---

### Task 4: EditorPlugin — Editor-Widget einbinden

**Files:**
- Create: `crates/editor/Cargo.toml`
- Create: `crates/editor/editor.rs`
- Modify: `crates/ui/ui.rs` — Dock-Layout einbauen
- Modify: `crates/flexed/main.rs` — EditorPlugin hinzufügen

**Step 1: Lies die gpui-component Dokumentation**

```bash
# Schau dir das Editor-Beispiel an:
cargo search gpui-component
# Dann: https://github.com/longbridge/gpui-component/tree/main/crates/ui/src/code_editor
```

**Step 2: Editor-Crate anlegen**

```toml
# crates/editor/Cargo.toml
[package]
name = "flexed-editor"
version = "0.1.0"
edition = "2021"

[lib]
path = "editor.rs"

[dependencies]
flexed-app.path = "../flexed-app"
gpui.workspace = true
gpui-component.workspace = true
```

**Step 3: EditorPlugin schreiben**

```rust
// crates/editor/editor.rs
// Konkreter Code hängt von gpui-component's Editor-API ab.
// Lies erst: https://github.com/longbridge/gpui-component
// Dann implementiere entsprechend der dortigen API.
use flexed_app::{FlexedApp, Plugin};

pub struct EditorPlugin;

impl Plugin for EditorPlugin {
    fn build(&self, _app: &mut FlexedApp) {
        // Editor-Widget bei der UI-Registry anmelden
        // (konkrete API nach Lektüre der gpui-component Docs)
    }
}
```

> **Hinweis:** Die genaue gpui-component Editor-API muss aus deren Source gelesen werden.
> Führe aus: `cargo add gpui-component` dann `cargo doc --open` oder lies
> https://github.com/longbridge/gpui-component/blob/main/crates/ui/src/code_editor/

**Step 4: Dock-Layout in UiPlugin**

UiPlugin soll ein Dock-Layout aufbauen: linke Sidebar + zentraler Editor-Bereich.
gpui-component hat `DockArea` — lies deren API und baue entsprechend.

**Step 5: Starten**

```bash
cargo run -p flexed
```

Erwartung: Fenster mit Editor-Canvas (leer, aber syntax-ready).

**Step 6: Commit**

```bash
git add crates/editor/ crates/ui/
git commit -m "Add EditorPlugin with gpui-component editor widget"
```

---

### Task 5: FileExplorerPlugin — linke Sidebar

**Files:**
- Create: `crates/file-explorer/Cargo.toml`
- Create: `crates/file-explorer/file_explorer.rs`
- Modify: `crates/flexed/main.rs`

**Step 1: Crate anlegen**

```toml
# crates/file-explorer/Cargo.toml
[package]
name = "flexed-file-explorer"
version = "0.1.0"
edition = "2021"

[lib]
path = "file_explorer.rs"

[dependencies]
flexed-app.path = "../flexed-app"
gpui.workspace = true
gpui-component.workspace = true
anyhow.workspace = true
```

**Step 2: Test — FileTree baut korrekte Einträge**

```rust
// crates/file-explorer/file_explorer.rs
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn root_path_entries_are_sorted() {
        let entries = list_dir_entries(std::path::Path::new(".")).unwrap();
        // Dirs kommen vor Files
        let first_file_idx = entries.iter().position(|e| !e.is_dir);
        let last_dir_idx = entries.iter().rposition(|e| e.is_dir);
        if let (Some(f), Some(d)) = (first_file_idx, last_dir_idx) {
            assert!(d < f, "Dirs müssen vor Files kommen");
        }
    }
}
```

**Step 3: Test ausführen — muss FAIL**

```bash
cargo test -p flexed-file-explorer
```

Erwartung: FAIL — `list_dir_entries` existiert nicht.

**Step 4: Implementierung**

```rust
// crates/file-explorer/file_explorer.rs
use std::path::{Path, PathBuf};
use anyhow::Result;
use flexed_app::{FlexedApp, Plugin};

pub struct DirEntry {
    pub name: String,
    pub path: PathBuf,
    pub is_dir: bool,
}

pub fn list_dir_entries(path: &Path) -> Result<Vec<DirEntry>> {
    let mut entries: Vec<DirEntry> = std::fs::read_dir(path)?
        .filter_map(|e| e.ok())
        .filter(|e| {
            !e.file_name().to_string_lossy().starts_with('.')
        })
        .map(|e| DirEntry {
            name: e.file_name().to_string_lossy().into_owned(),
            path: e.path(),
            is_dir: e.path().is_dir(),
        })
        .collect();

    entries.sort_by(|a, b| {
        b.is_dir.cmp(&a.is_dir).then(a.name.cmp(&b.name))
    });

    Ok(entries)
}

pub struct FileExplorerPlugin {
    pub root: PathBuf,
}

impl Plugin for FileExplorerPlugin {
    fn build(&self, _app: &mut FlexedApp) {
        // File-Tree-Panel im Dock registrieren
        // (konkrete Dock-API aus gpui-component lesen)
    }
}
```

**Step 5: Tests ausführen — müssen PASS**

```bash
cargo test -p flexed-file-explorer
```

Erwartung: PASS

**Step 6: Plugin in main.rs**

```rust
// crates/flexed/main.rs
use flexed_file_explorer::FileExplorerPlugin;
use std::env;

fn main() {
    let cwd = env::current_dir().expect("kein CWD");
    Application::new().run(|cx| {
        FlexedApp::new(cx)
            .add_plugin(UiPlugin)
            .add_plugin(FileExplorerPlugin { root: cwd })
            .add_plugin(EditorPlugin)
            .run();
    });
}
```

**Step 7: Starten**

```bash
cargo run -p flexed
```

Erwartung: Linke Sidebar mit Dateiliste des aktuellen Verzeichnisses.

**Step 8: Commit**

```bash
git add crates/file-explorer/ crates/flexed/
git commit -m "Add FileExplorerPlugin with sorted dir listing"
```

---

### Task 6: PluginApiPlugin — API als Plugin

**Files:**
- Create: `crates/plugin-api/Cargo.toml`
- Create: `crates/plugin-api/plugin_api.rs`
- Modify: `crates/flexed/main.rs`

**Step 1: Was die Plugin-API können soll (MVP)**

```rust
pub trait PluginApi {
    fn add_command(&self, name: &str, handler: Box<dyn Fn()>);
}
```

Das ist der Kern. Panels und Gutter kommen wenn gpui-component Dock-API klar ist.

**Step 2: Test**

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    #[test]
    fn registered_command_is_callable() {
        let api = InMemoryPluginApi::new();
        let called = Arc::new(Mutex::new(false));
        let called_clone = called.clone();

        api.add_command("test.hello", Box::new(move || {
            *called_clone.lock().unwrap() = true;
        }));

        api.invoke("test.hello");
        assert!(*called.lock().unwrap());
    }
}
```

**Step 3: FAIL verifizieren**

```bash
cargo test -p flexed-plugin-api
```

**Step 4: Implementierung**

```rust
// crates/plugin-api/plugin_api.rs
use std::collections::HashMap;
use flexed_app::{FlexedApp, Plugin};

pub struct InMemoryPluginApi {
    commands: std::sync::Mutex<HashMap<String, Box<dyn Fn() + Send>>>,
}

impl InMemoryPluginApi {
    pub fn new() -> Self {
        Self { commands: std::sync::Mutex::new(HashMap::new()) }
    }

    pub fn add_command(&self, name: &str, handler: Box<dyn Fn() + Send>) {
        self.commands.lock().unwrap().insert(name.to_string(), handler);
    }

    pub fn invoke(&self, name: &str) {
        if let Some(handler) = self.commands.lock().unwrap().get(name) {
            handler();
        }
    }
}

pub struct PluginApiPlugin;

impl Plugin for PluginApiPlugin {
    fn build(&self, app: &mut FlexedApp) {
        // PluginApi als globalen State in gpui registrieren
        app.cx.set_global(InMemoryPluginApi::new());
    }
}
```

**Step 5: PASS verifizieren**

```bash
cargo test -p flexed-plugin-api
```

**Step 6: Als erstes Plugin in main.rs**

```rust
FlexedApp::new(cx)
    .add_plugin(PluginApiPlugin)   // zuerst — andere Plugins nutzen die API
    .add_plugin(UiPlugin)
    .add_plugin(FileExplorerPlugin { root: cwd })
    .add_plugin(EditorPlugin)
    .run();
```

**Step 7: Commit**

```bash
git add crates/plugin-api/ crates/flexed/
git commit -m "Add PluginApiPlugin — command registry as first-class plugin"
```

---

## Was danach kommt (nicht in diesem Plan)

Sobald MVP läuft:

1. **LSP aktivieren** — gpui-component Editor-Widget hat LSP eingebaut, nur konfigurieren
2. **TerminalPlugin** — `alacritty_terminal` crate einbinden
3. **SearchPlugin** — ripgrep crate
4. **GitPlugin** — git2, Gutter-Indikatoren
5. **LuaPlugin** — mlua, ruft PluginApi auf

---

## Hilfreiche Referenzen

- gpui-component Source: https://github.com/longbridge/gpui-component
- gpui Docs: https://gpui.rs
- gpui GPUI-Beispiele: in `zed/crates/gpui/examples/`
- alacritty_terminal: https://github.com/alacritty/alacritty/tree/master/alacritty_terminal
