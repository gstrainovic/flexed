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
