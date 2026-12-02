use std::collections::VecDeque;
use std::panic::AssertUnwindSafe;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};

use serde_json::Value;

pub struct Answer {
    pub status: u16,
    pub body: Vec<u8>,
}

pub trait Backend: Send + Sync {
    fn ask(&self, method: &str, path: &str, body: &[u8]) -> Answer;
}

impl Backend for launcher::api::Api {
    fn ask(&self, method: &str, path: &str, body: &[u8]) -> Answer {
        let reply = self.handle(method, path, Some(crate::ORIGIN), body);
        Answer { status: reply.status, body: reply.body }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Tag {
    Profiles,
    Server,
    Servers,
    Launch,
    Play(String),
    ServerStart,
    ServerStop,
    SaveProfile,
    SaveServer,
    Folder,
    Instance(String),
    ModAction(String),
    OpenUrl,
    ServerFolder,
    Mods(crate::pages::add_mod::Ask),
    Eula,
    OpenLink,
    Accounts,
    Skin(String),
    AccountUse,
    AccountAdd,
    AccountSignOut,
    Java,
    JavaFound,
    JavaStart,
    JavaStop,
    PrismFound,
    Prism,
    PrismStart,
    PrismStop,
    SignIn,
    PackPick,
    PackRead,
    PackInstall,
    PackInstallState,
    Place,
}

#[derive(Clone, Debug)]
pub struct Done {
    pub tag: Tag,
    pub status: u16,
    pub body: Value,
}

pub enum Bridge {
    Threads { backend: Arc<dyn Backend>, tx: Sender<Done>, rx: Receiver<Done>, pending: usize },
    Inline { backend: Arc<dyn Backend>, done: VecDeque<Done> },
}

fn run(backend: &dyn Backend, tag: Tag, method: &str, path: &str, body: Option<Value>) -> Done {
    let bytes = body.map(|b| b.to_string().into_bytes()).unwrap_or_default();
    let a = backend.ask(method, path, &bytes);
    Done { tag, status: a.status, body: serde_json::from_slice(&a.body).unwrap_or(Value::Null) }
}

impl Bridge {
    pub fn threads(backend: Arc<dyn Backend>) -> Bridge {
        let (tx, rx) = channel();
        Bridge::Threads { backend, tx, rx, pending: 0 }
    }

    pub fn inline(backend: Arc<dyn Backend>) -> Bridge {
        Bridge::Inline { backend, done: VecDeque::new() }
    }

    pub fn send(&mut self, tag: Tag, method: &str, path: &str, body: Option<Value>) {
        match self {
            Bridge::Threads { backend, tx, pending, .. } => {
                *pending += 1;
                let (backend, tx) = (backend.clone(), tx.clone());
                let (method, path) = (method.to_string(), path.to_string());
                std::thread::spawn(move || {
                    let asked = tag.clone();
                    let done = std::panic::catch_unwind(AssertUnwindSafe(|| run(&*backend, asked, &method, &path, body)))
                        .unwrap_or_else(|_| Done { tag, status: 500, body: Value::Null });
                    let _ = tx.send(done);
                });
            }
            Bridge::Inline { backend, done } => done.push_back(run(&**backend, tag, method, path, body)),
        }
    }

    pub fn take(&mut self) -> Vec<Done> {
        match self {
            Bridge::Threads { rx, pending, .. } => {
                let got: Vec<Done> = rx.try_iter().collect();
                *pending = pending.saturating_sub(got.len());
                got
            }
            Bridge::Inline { done, .. } => done.drain(..).collect(),
        }
    }

    pub fn busy(&self) -> bool {
        match self {
            Bridge::Threads { pending, .. } => *pending > 0,
            Bridge::Inline { done, .. } => !done.is_empty(),
        }
    }
}
