//! Open tracking: the pixel server Tegami sends opens to (tegami-pixel, a Cloudflare
//! Worker), its secret, and asking it which sent emails were opened.
//!
//! The server's address is a small settings file of its own (`tracking.json`); the secret,
//! shared with the server, is kept in the encrypted store, never in a settings file.

use std::sync::{Arc, Mutex, PoisonError, RwLock};
use std::time::Duration;

use nimbra_core::store::Store;
use serde::{Deserialize, Serialize};

const FILE: &str = "tracking.json";
const SECRET: &str = "secret";

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// The pixel server, like `https://tegami-pixel.example.workers.dev`. Empty: not set up.
    pub server: String,
}

impl Settings {
    /// The server's address without a trailing slash, if one is set.
    pub fn server(&self) -> Option<&str> {
        Some(self.server.trim().trim_end_matches('/')).filter(|s| !s.is_empty())
    }
}

fn current() -> &'static RwLock<Option<Settings>> {
    static CURRENT: RwLock<Option<Settings>> = RwLock::new(None);
    &CURRENT
}

/// The settings. Reads a small file the first time: fine on any thread.
pub fn load() -> Settings {
    if let Some(s) = current()
        .read()
        .unwrap_or_else(PoisonError::into_inner)
        .clone()
    {
        return s;
    }
    let settings: Settings = crate::folders::data_file(FILE)
        .and_then(|path| std::fs::read(path).ok())
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default();
    *current().write().unwrap_or_else(PoisonError::into_inner) = Some(settings.clone());
    settings
}

/// Changes the settings and saves them (written atomically).
pub fn change(edit: impl FnOnce(&mut Settings)) -> Settings {
    let mut settings = load();
    edit(&mut settings);
    *current().write().unwrap_or_else(PoisonError::into_inner) = Some(settings.clone());
    if !cfg!(test)
        && let Err(e) = crate::folders::data_file(FILE)
            .ok_or_else(|| std::io::Error::other("no data folder"))
            .and_then(|path| {
                let json = serde_json::to_vec_pretty(&settings)?;
                crate::folders::write_whole(&path, &json)
            })
    {
        eprintln!("tegami: could not save the tracking settings ({e})");
    }
    if !cfg!(test) {
        std::thread::spawn(arm);
    }
    settings
}

/// Hands the server and secret to the mail engine, which adds the pixel to the mail sent
/// from now on (`nimbra_core::pixel`), or stops when either is missing. Blocking (the
/// secret): off the main thread.
pub fn arm() {
    let server = load().server().map(str::to_string);
    let secret = server.as_ref().and_then(|_| secret());
    nimbra_core::pixel::set(server.as_deref().zip(secret.as_deref()));
}

/// The store the secret is kept in, opened once. Blocking (the keychain may ask): never on
/// the main thread.
fn store() -> Option<Arc<Store>> {
    static OPENED: Mutex<Option<Arc<Store>>> = Mutex::new(None);
    let mut opened = OPENED.lock().unwrap_or_else(PoisonError::into_inner);
    if opened.is_none() {
        *opened = Store::open_shared("tracking").ok().map(Arc::new);
    }
    opened.clone()
}

/// The secret shared with the pixel server, if one was saved. Blocking. A debug build
/// takes `TEGAMI_TRACKING_SECRET` over it (`run.sh --pixel`, against a local server); a
/// release build never reads it.
pub fn secret() -> Option<String> {
    #[cfg(debug_assertions)]
    if let Some(secret) = std::env::var("TEGAMI_TRACKING_SECRET")
        .ok()
        .filter(|s| !s.trim().is_empty())
    {
        return Some(secret);
    }
    store()?
        .load::<String>(SECRET)
        .filter(|s| !s.trim().is_empty())
}

/// Saves the secret (or, empty, forgets it). Blocking.
pub fn set_secret(secret: &str) -> Result<(), Error> {
    store()
        .ok_or(Error::Failed)?
        .save(SECRET, &secret.trim().to_string())
        .map_err(|_| Error::Failed)?;
    arm();
    Ok(())
}

/// A sent email that was opened, as the pixel server tells it.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Opened {
    /// The email's Message-ID header, with its angle brackets.
    pub message_id: String,
    pub opens: u32,
    /// Unix milliseconds.
    pub first_at: i64,
    pub last_at: i64,
    /// Who opened it, where each recipient got their own copy (none for a shared one).
    #[serde(default)]
    pub recipients: Vec<String>,
    /// The subject the pixel was signed with, for an email not on this computer.
    #[serde(default)]
    pub subject: Option<String>,
}

/// A page of opened emails, the latest opened first.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Page {
    pub items: Vec<Opened>,
    /// The next page's number; None after the last.
    pub next: Option<u32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// No server or no secret yet (Settings › Privacy).
    NotSetUp,
    /// The server turned the secret down.
    Refused,
    /// Unreachable, or an answer that is not one.
    Failed,
}

pub const PAGE: usize = 30;

/// Page `page` (from 1) of opened emails. Network and the keychain, blocking: off the main
/// thread.
pub fn activity(page: u32) -> Result<Page, Error> {
    let settings = load();
    let server = settings.server().ok_or(Error::NotSetUp)?;
    let secret = secret().ok_or(Error::NotSetUp)?;
    // `http::settings` never carries the Authorization header along a redirect.
    let agent = crate::http::agent(
        crate::http::settings()
            .timeout_global(Some(Duration::from_secs(15)))
            .build(),
    );
    let request = agent
        .get(format!("{server}/activity"))
        .query("page", page.to_string())
        .query("perPage", PAGE.to_string())
        .header("Authorization", format!("Bearer {secret}"));
    match request.call() {
        Ok(mut answer) => answer.body_mut().read_json().map_err(|_| Error::Failed),
        Err(ureq::Error::StatusCode(401)) => Err(Error::Refused),
        Err(_) => Err(Error::Failed),
    }
}

/// How often, and when last, a sent email was opened.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Seen {
    pub opens: u32,
    pub last_at: i64,
}

#[derive(Deserialize)]
struct Open {
    message_id: String,
    at: i64,
}

/// A Message-ID without its angle brackets, as the opens are matched by.
pub fn bare(message_id: &str) -> &str {
    message_id.trim().trim_matches(|c| c == '<' || c == '>')
}

/// The opens of these sent emails (bare Message-IDs, at most 100: the server's limit),
/// by bare Message-ID; one never opened is missing. Network and the keychain, blocking:
/// off the main thread.
pub fn opens(ids: &[String]) -> Result<std::collections::HashMap<String, Seen>, Error> {
    let settings = load();
    let server = settings.server().ok_or(Error::NotSetUp)?;
    let secret = secret().ok_or(Error::NotSetUp)?;
    let agent = crate::http::agent(
        crate::http::settings()
            .timeout_global(Some(Duration::from_secs(15)))
            .build(),
    );
    let mut found: Vec<Open> = Vec::new();
    // 100 a request, which keeps its address short.
    for ids in ids.chunks(100) {
        // The pixel carries the Message-ID as the header has it, in angle brackets.
        let mut request = agent
            .get(format!("{server}/opens"))
            .header("Authorization", format!("Bearer {secret}"));
        for id in ids {
            request = request.query("message_id", format!("<{}>", bare(id)));
        }
        let page: Vec<Open> = match request.call() {
            Ok(mut answer) => answer.body_mut().read_json().map_err(|_| Error::Failed)?,
            Err(ureq::Error::StatusCode(401)) => return Err(Error::Refused),
            Err(_) => return Err(Error::Failed),
        };
        found.extend(page);
    }
    Ok(tally(found))
}

fn tally(found: Vec<Open>) -> std::collections::HashMap<String, Seen> {
    let mut seen = std::collections::HashMap::<String, Seen>::new();
    for open in found {
        let s = seen.entry(bare(&open.message_id).to_string()).or_insert(Seen {
            opens: 0,
            last_at: open.at,
        });
        s.opens += 1;
        s.last_at = s.last_at.max(open.at);
    }
    seen
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_server_is_trimmed_and_empty_is_none() {
        let set = |s: &str| Settings { server: s.into() };
        assert_eq!(set(" https://px.test/ ").server(), Some("https://px.test"));
        assert_eq!(set("  ").server(), None);
        assert_eq!(Settings::default().server(), None);
    }

    #[test]
    fn opens_are_counted_by_bare_message_id() {
        let found: Vec<Open> = serde_json::from_str(
            r#"[{"message_id":"<a@b>","recipient":"x@y.z","at":1},
                {"message_id":"<c@d>","at":2},
                {"message_id":"<a@b>","at":5,"ua":"Mail"}]"#,
        )
        .expect("opens");
        let seen = tally(found);
        assert_eq!(seen["a@b"], Seen { opens: 2, last_at: 5 });
        assert_eq!(seen["c@d"], Seen { opens: 1, last_at: 2 });
        assert_eq!(bare(" <a@b> "), "a@b");
    }

    #[test]
    fn a_page_reads_as_the_server_writes_it() {
        let page: Page = serde_json::from_str(
            r#"{"items":[{"message_id":"<a@b>","opens":3,"first_at":1,"last_at":2,"recipients":["x@y.z"]},
                         {"message_id":"<c@d>","opens":1,"first_at":5,"last_at":5}],
                "page":1,"perPage":30,"next":2}"#,
        )
        .expect("a page");
        assert_eq!(page.items.len(), 2);
        assert_eq!(page.items[0].recipients, ["x@y.z"]);
        assert!(page.items[1].recipients.is_empty());
        assert_eq!(page.next, Some(2));
    }
}
