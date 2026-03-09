use gpui::{App, Global};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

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

    pub fn run(&mut self) {}
}

pub struct InMemoryPluginApi {
    commands: Mutex<HashMap<String, Arc<dyn Fn() + Send + Sync>>>,
}

impl Global for InMemoryPluginApi {}

impl Default for InMemoryPluginApi {
    fn default() -> Self {
        Self::new()
    }
}

impl InMemoryPluginApi {
    pub fn new() -> Self {
        Self {
            commands: Mutex::new(HashMap::new()),
        }
    }

    pub fn get_api(cx: &App) -> &Self {
        cx.global::<Self>()
    }

    pub fn add_command(&self, name: &str, handler: Arc<dyn Fn() + Send + Sync>) {
        self.commands
            .lock()
            .unwrap()
            .insert(name.to_string(), handler);
    }

    pub fn invoke(&self, name: &str) {
        let handler = self.commands.lock().unwrap().get(name).cloned();
        if let Some(handler) = handler {
            handler();
        }
    }
}

pub struct PluginApiPlugin;

impl Plugin for PluginApiPlugin {
    fn build(&self, app: &mut FlexedApp) {
        app.cx.set_global(InMemoryPluginApi::new());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};

    #[test]
    fn registered_command_is_callable() {
        let api = InMemoryPluginApi::new();
        let called = Arc::new(AtomicBool::new(false));
        let called_clone = called.clone();

        api.add_command(
            "test.hello",
            Arc::new(move || {
                called_clone.store(true, Ordering::SeqCst);
            }),
        );

        api.invoke("test.hello");
        assert!(called.load(Ordering::SeqCst));
    }
}
