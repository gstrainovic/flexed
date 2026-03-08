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

    pub fn run(&mut self) {}
}
