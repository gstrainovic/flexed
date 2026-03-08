# Flexed — Design Document

**Datum:** 2026-03-08
**Status:** Entwurf

---

## Ziel

Minimaler, modularer Code-Editor in Rust.
Alles ist Plugin. Nichts ist Core außer dem Plugin-System selbst.

**Nicht-Ziele:**
- Kein AI-Zwang
- Kein Collab
- Kein Auto-Update
- Kein Telemetry
- Kein Lua Day-1 (aber Plugin-API ist dafür ausgelegt)

---

## Kernprinzip

```
main.rs = Plugin-Registry + gpui-App-Init
```

Das ist alles was "Core" bedeutet — ca. 50–100 Zeilen.
Was nicht in `main.rs` steht, wird nicht compiliert.

```rust
fn main() {
    gpui::Application::new().run(|cx| {
        FlexedApp::new(cx)
            .add_plugin(PluginApiPlugin)   // Plugin-API als Plugin
            .add_plugin(UiPlugin)          // gpui-component Setup
            .add_plugin(FileExplorerPlugin)// linke Sidebar
            .add_plugin(EditorPlugin)      // Editor-Canvas
            .run();
    });
}
```

---

## Architektur

```
┌─────────────────────────────────────────────────┐
│                   main.rs                       │
│           FlexedApp + add_plugin()              │
├─────────────────────────────────────────────────┤
│                                                 │
│  PluginApiPlugin     ← auch ein Plugin          │
│  ┌─────────────────────────────────────────┐   │
│  │ register_panel(id, view)                │   │
│  │ add_command(name, handler)              │   │
│  │ set_gutter(buffer, line, icon)          │   │
│  │ on_buffer_change(handler)              │   │
│  └─────────────────────────────────────────┘   │
│                                                 │
│  UiPlugin            ← gpui-component init      │
│  FileExplorerPlugin  ← linkes Panel             │
│  EditorPlugin        ← Editor-Canvas + LSP      │
│                                                 │
├─────────────────────────────────────────────────┤
│         gpui-component (UI-Foundation)          │
│   Editor · Dock · Panels · Tree-sitter · Rope  │
└─────────────────────────────────────────────────┘
```

---

## Plugin-Trait

Bevy-inspiriert, minimal:

```rust
pub trait Plugin {
    fn build(&self, app: &mut FlexedApp);
}

impl FlexedApp {
    pub fn add_plugin(&mut self, plugin: impl Plugin) -> &mut Self {
        plugin.build(self);
        self
    }
}
```

Kein Runtime-Loading. Kein dlopen. Kein WASM (vorerst).
Plugin = Rust-Crate = Cargo-Dependency.

---

## Lua-Strategie (später)

Plugin-API ist von Anfang an so designed, dass ein `LuaPlugin` sie aufrufen kann:

```
Lua-Script → LuaPlugin (Rust) → PluginApi → gpui-component
```

Kein bestehender Plugin-Code ändert sich wenn Lua dazukommt.
Lua sieht nie gpui direkt — nur die Plugin-API.

---

## UI-Stack

| Schicht | Technologie |
|---|---|
| Renderer | GPUI (Zed-Framework, standalone via gpui.rs) |
| Komponenten | gpui-component (60+ Komponenten, Apache 2.0) |
| Text-Buffer | Rope (via gpui-component) |
| Syntax | Tree-sitter (via gpui-component) |
| LSP-UI | gpui-component Editor-Widget |
| Layout | Dock-Layout (gpui-component) |

---

## MVP — Erster Start

Zwei Plugins, Editor öffnet sich:

```
PluginApiPlugin    — Plugin-API registrieren
UiPlugin           — gpui-component initialisieren, Dock-Layout
FileExplorerPlugin — linkes Panel, Dateibaum
EditorPlugin       — Editor-Canvas, Syntax-Highlighting, LSP
```

**Kein Terminal. Kein Git. Kein Search.** Das sind die nächsten Plugins.

---

## Spätere Plugins (Reihenfolge nach Nutzen)

```
TerminalPlugin     — alacritty_terminal eingebettet
SearchPlugin       — Datei/Text-Suche, ripgrep
GitPlugin          — git2, Gutter-Indikatoren, Blame
VimPlugin          — Modal editing
LuaPlugin          — Runtime-Scripting via mlua
ThemePlugin        — Theme-Switching
```

---

## Verzeichnisstruktur

```
~/projects/flexed/
├── Cargo.toml              ← Workspace
├── crates/
│   ├── flexed/             ← main.rs (~50 Zeilen)
│   ├── flexed-app/         ← FlexedApp, Plugin-Trait
│   ├── plugin-api/         ← PluginApiPlugin
│   ├── ui/                 ← UiPlugin (gpui-component init)
│   ├── file-explorer/      ← FileExplorerPlugin
│   └── editor/             ← EditorPlugin
└── docs/
    └── plans/
        └── 2026-03-08-flexed-design.md
```

---

## Nicht-Entscheidungen (bewusst offen gelassen)

- **Konfigurationsformat:** TOML wahrscheinlich, aber per ConfigPlugin austauschbar
- **Keybinding-System:** Teil von PluginApiPlugin, TOML-basiert
- **WASM-Plugins:** Nicht Day-1, aber Plugin-Trait könnte später auch WASM laden
