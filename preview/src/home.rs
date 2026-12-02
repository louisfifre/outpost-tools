use mere_math::Vec2;
use mere_ui::Ui;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pixels {
    pub w: u32,
    pub h: u32,
    pub rgba: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct AccountEntry {
    pub name: String,
    pub in_use: bool,
    pub face: Option<Pixels>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AccountMenu {
    pub accounts: Vec<AccountEntry>,
    pub figure: Option<Pixels>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum AccountAsk {
    Opened,
    Use(String),
    Add,
    SignOut(String),
}

pub trait Home {
    fn build(&mut self, ui: &mut Ui, size: Vec2);
    fn act(&mut self) -> bool;
    fn poll(&mut self, now: f64, on_screen: bool) -> bool;
    fn wake_in(&self, now: f64) -> Option<f32>;
    fn shown(&mut self);
    fn account(&self) -> Option<String>;
    fn account_menu(&self) -> std::sync::Arc<AccountMenu> {
        std::sync::Arc::default()
    }
    fn account_ask(&mut self, _ask: AccountAsk) {}
    fn bare_bar(&self) -> bool {
        false
    }
    fn as_any(&self) -> &dyn std::any::Any;
}
