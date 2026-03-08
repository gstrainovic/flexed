// Re-export core types from plugin-api so existing code using flexed-app continues to work
pub use flexed_plugin_api::{FlexedApp, Plugin};

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::TestAppContext;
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
        let cx = TestAppContext::single();
        cx.update(|cx| {
            let mut app = FlexedApp::new(cx);
            app.add_plugin(plugin);
        });
        assert!(*called.lock().unwrap(), "Plugin::build must be called during add_plugin");
    }

    #[test]
    fn multiple_plugins_can_be_added() {
        let called1 = Arc::new(Mutex::new(false));
        let called2 = Arc::new(Mutex::new(false));

        let cx = TestAppContext::single();
        cx.update(|cx| {
            let mut app = FlexedApp::new(cx);
            app.add_plugin(TestPlugin {
                called: called1.clone(),
            });
            app.add_plugin(TestPlugin {
                called: called2.clone(),
            });
        });

        assert!(*called1.lock().unwrap(), "First plugin must be called");
        assert!(*called2.lock().unwrap(), "Second plugin must be called");
    }
}
