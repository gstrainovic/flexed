pub trait Plugin: 'static {
    fn build(&self, app: &mut FlexedApp);
}

pub struct FlexedApp {
    plugins: Vec<Box<dyn Plugin>>,
}

impl FlexedApp {
    pub fn new() -> Self {
        Self {
            plugins: Vec::new(),
        }
    }

    pub fn add_plugin(&mut self, plugin: impl Plugin + 'static) -> &mut Self {
        plugin.build(self);
        self.plugins.push(Box::new(plugin));
        self
    }

    pub fn run(&mut self) {
        // Stub — will be wired to gpui App in Task 3
    }
}

impl Default for FlexedApp {
    fn default() -> Self {
        Self::new()
    }
}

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
        let called = Arc::new(Mutex::new(false));
        let plugin = TestPlugin {
            called: called.clone(),
        };
        let mut app = FlexedApp::new();
        app.add_plugin(plugin);
        assert!(*called.lock().unwrap(), "Plugin::build must be called during add_plugin");
    }

    #[test]
    fn multiple_plugins_can_be_added() {
        let called1 = Arc::new(Mutex::new(false));
        let called2 = Arc::new(Mutex::new(false));

        let mut app = FlexedApp::new();
        app.add_plugin(TestPlugin {
            called: called1.clone(),
        });
        app.add_plugin(TestPlugin {
            called: called2.clone(),
        });

        assert!(*called1.lock().unwrap(), "First plugin must be called");
        assert!(*called2.lock().unwrap(), "Second plugin must be called");
    }
}
