pub mod add_mod;
pub mod from_file;
pub mod profile;
pub mod server;
pub mod setup;

#[derive(Clone, Debug, PartialEq)]
pub enum Page {
    Profile(String),
    AddMod(String),
    Server,
    Setup,
    FromFile,
}

#[derive(Default)]
pub struct Pages {
    pub profile: profile::State,
    pub add_mod: add_mod::State,
    pub server: server::State,
    pub setup: setup::State,
    pub from_file: from_file::State,
}
