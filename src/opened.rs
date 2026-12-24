//! Whether an email the user sent was opened: an eye on its row in the list, in the accent
//! colour once opened, muted until then. Only with a tracking server set up (Settings ›
//! Privacy › Open tracking), and only on rows whose latest message is the user's.
//!
//! The rows in view are asked about together (`/opens` on the pixel server), again at
//! most once a minute while the list is drawn.
//!
//! On every check for mail the newest opens are looked at too (`watch_opens`): one newer
//! than the last seen turns its eye on and, with notifications on, says so. Opens while
//! the app was closed are taken stock of at launch, not announced.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use super::*;
use crate::tracking::{self, Seen};

/// How long what the server said is kept before the rows in view are asked about again.
const FRESH: Duration = Duration::from_secs(60);

#[derive(Default)]
pub(super) struct Opens {
    /// A tracking server answered: the eyes are drawn.
    on: bool,
    /// By bare Message-ID: `Some` opened, `None` asked and not opened.
    seen: HashMap<String, Option<Seen>>,
    asking: bool,
    asked: Option<Instant>,
    /// The newest open seen, Unix ms: newer ones are announced. `None` before the first look.
    heard: Option<i64>,
    watching: bool,
}

/// The opens newer than `heard` (none at the first look), and the newest open now.
fn fresh(heard: Option<i64>, items: &[tracking::Opened]) -> (Vec<&tracking::Opened>, Option<i64>) {
    let newest = items.iter().map(|o| o.last_at).max().max(heard);
    let Some(heard) = heard else {
        return (Vec::new(), newest.or(Some(0)));
    };
    (items.iter().filter(|o| o.last_at > heard).collect(), newest)
}

impl Opens {
    /// Whether these rows' ids are worth asking the server about now.
    fn due(&self, ids: &[String]) -> bool {
        if self.asking || ids.is_empty() {
            return false;
        }
        let stale = self.asked.is_none_or(|at| at.elapsed() >= FRESH);
        stale || (self.on && ids.iter().any(|id| !self.seen.contains_key(id)))
    }

    fn take(&mut self, ids: &[String], answer: Result<HashMap<String, Seen>, tracking::Error>) {
        self.asking = false;
        self.asked = Some(Instant::now());
        match answer {
            Ok(mut found) => {
                self.on = true;
                for id in ids {
                    self.seen.insert(id.clone(), found.remove(id));
                }
            }
            Err(tracking::Error::NotSetUp) => {
                self.on = false;
                self.seen.clear();
            }
            // Unreachable or refused: what was known stays, and is asked again later.
            Err(_) => {}
        }
    }
}

impl Nimbra {
    /// Looks at the newest opens on the pixel server (`fresh`), while no look is under way.
    pub(super) fn watch_opens(&mut self, cx: &mut Context<Self>) {
        if self.opens.watching {
            return;
        }
        self.opens.watching = true;
        let kept: Vec<(String, Option<Arc<nimbra_core::mailstore::MailStore>>)> = self
            .settings
            .accounts
            .iter()
            .filter(|account| !self.settings.is_off(&account.id))
            .map(|account| (account.id.clone(), self.db_of(&account.id)))
            .collect();
        let heard = self.opens.heard;
        cx.spawn(async move |this, cx| {
            let found = cx
                .background_spawn(async move {
                    let page = tracking::activity(1)?;
                    let (news, newest) = fresh(heard, &page.items);
                    // Each new one's thread on this computer, for its notification to open.
                    let news: Vec<_> = news
                        .into_iter()
                        .map(|o| {
                            let at = kept.iter().find_map(|(account, db)| {
                                let db = db.as_ref()?;
                                let thread = db.find_message(&o.message_id).ok()??;
                                let subject = db.thread(&thread).ok()??.subject;
                                Some((format!("acct:{account}:{thread}"), subject))
                            });
                            (o.clone(), at)
                        })
                        .collect();
                    Ok::<_, tracking::Error>((news, newest))
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.opens.watching = false;
                let Ok((news, newest)) = found else { return };
                this.opens.heard = newest;
                for (opened, at) in news {
                    this.opens.on = true;
                    let seen = Seen {
                        opens: opened.opens,
                        last_at: opened.last_at,
                    };
                    this.opens
                        .seen
                        .insert(tracking::bare(&opened.message_id).to_string(), Some(seen));
                    if this.settings.notifications {
                        let (id, subject) = at.unwrap_or_else(|| {
                            (opened.message_id.clone(), opened.subject.clone().unwrap_or_default())
                        });
                        let (title, body) = announced(&opened, &subject);
                        crate::notify::show(&id, &title, &body, this.settings.notify_sound);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// The bare Message-ID of a row's latest message when the user sent it.
    pub(super) fn sent_by_me(&self, m: &Mail) -> Option<String> {
        let latest = m.cast.senders.first()?;
        let own = self.own_addresses(self.account_of(m));
        if !own.iter().any(|a| a.eq_ignore_ascii_case(&latest.address)) {
            return None;
        }
        let id = m.latest_message_id.as_deref().or(m.message_ids.last().map(String::as_str))?;
        Some(tracking::bare(id).to_string()).filter(|id| !id.is_empty())
    }

    /// Asks the server about the rows in view (their bare ids), when that is due.
    pub(super) fn want_opens(&self, ids: Vec<String>, cx: &mut Context<Self>) {
        if !self.opens.due(&ids) {
            return;
        }
        cx.spawn(async move |this, cx| {
            let ids = this.update(cx, |this, _| {
                // Asked already, between the frame and now.
                (this.opens.due(&ids)).then(|| {
                    this.opens.asking = true;
                    ids
                })
            });
            let Ok(Some(ids)) = ids else { return };
            let asked = ids.clone();
            let answer = cx
                .background_spawn(async move { tracking::opens(&asked) })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.opens.take(&ids, answer);
                cx.notify();
            });
        })
        .detach();
    }

    /// The eye on a row the user sent, once the server has answered for it.
    pub(super) fn opened_mark(&self, t: &Theme, m: &Mail) -> Option<AnyElement> {
        if !self.opens.on {
            return None;
        }
        let seen = *self.opens.seen.get(&self.sent_by_me(m)?)?;
        let words = said(seen);
        let colour = if seen.is_some() { t.violet } else { t.faint };
        Some(
            div()
                .id("opened")
                .flex_none()
                .ml_auto()
                .role(gpui::Role::Image)
                .aria_label(words.clone())
                .tooltip(crate::ui::tip(t.dark, words, ""))
                .child(crate::ui::icon("eye", 13., colour))
                .into_any_element(),
        )
    }
}

/// A new open's notification: its title and text.
fn announced(opened: &tracking::Opened, subject: &str) -> (String, String) {
    let title = if opened.opens > 1 {
        t!("opened-notify-again", count = opened.opens)
    } else {
        t!("opened-notify")
    };
    let subject = if subject.trim().is_empty() {
        t!("activity-unknown-subject").to_string()
    } else {
        subject.to_string()
    };
    let body = if opened.recipients.is_empty() {
        subject
    } else {
        t!("opened-notify-by", subject = subject, who = opened.recipients.join(", ")).to_string()
    };
    (title.to_string(), body)
}

#[cfg(test)]
impl Nimbra {
    /// As if the server answered for these ids.
    pub(super) fn opens_answered(&mut self, ids: &[String], found: HashMap<String, Seen>) {
        self.opens.take(ids, Ok(found));
    }
}

/// What the eye says: how often and when last it was opened, or that it has not been.
pub(super) fn said(seen: Option<Seen>) -> String {
    match seen {
        None => t!("list-not-opened").to_string(),
        Some(seen) => {
            let when = super::activity::when_label(seen.last_at);
            if seen.opens == 1 {
                t!("list-opened-once", when = when).to_string()
            } else {
                t!("list-opened-times", count = seen.opens, when = when).to_string()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn asked_once_a_minute_and_for_new_rows() {
        let mut opens = Opens::default();
        let ids = vec!["a@b".to_string()];
        assert!(opens.due(&ids), "nothing asked yet");
        opens.take(&ids, Ok(HashMap::from([("a@b".into(), Seen { opens: 2, last_at: 1 })])));
        assert!(opens.on);
        assert!(!opens.due(&ids), "just asked");
        assert!(opens.due(&["c@d".to_string()]), "a row not asked about");
        opens.take(&ids, Err(tracking::Error::NotSetUp));
        assert!(!opens.on && opens.seen.is_empty());
        assert!(!opens.due(&["c@d".to_string()]), "not set up: once a minute only");
    }

    #[test]
    fn only_opens_after_the_first_look_are_new() {
        let at = |id: &str, last_at| tracking::Opened {
            message_id: id.into(),
            opens: 1,
            first_at: last_at,
            last_at,
            recipients: Vec::new(),
            subject: None,
        };
        let items = [at("<a@x>", 100), at("<b@x>", 50)];
        // The first look takes stock: nothing announced.
        assert_eq!(fresh(None, &items), (vec![], Some(100)));
        assert_eq!(fresh(None, &[]), (vec![], Some(0)));
        // After it, only what is newer.
        let newer = [at("<c@x>", 120), at("<a@x>", 100)];
        let (news, newest) = fresh(Some(100), &newer);
        assert_eq!(news.iter().map(|o| o.message_id.as_str()).collect::<Vec<_>>(), ["<c@x>"]);
        assert_eq!(newest, Some(120));
        assert_eq!(fresh(Some(120), &newer), (vec![], Some(120)));
    }

    #[test]
    fn the_notification_names_the_email_and_who() {
        let mut o = tracking::Opened {
            message_id: "<a@x>".into(),
            opens: 1,
            first_at: 0,
            last_at: 0,
            recipients: vec!["sam@example.com".into()],
            subject: None,
        };
        let (title, body) = announced(&o, "Q4 plan");
        assert_eq!(title, t!("opened-notify").to_string());
        assert!(body.contains("Q4 plan") && body.contains("sam@example.com"));
        o.opens = 3;
        o.recipients.clear();
        let (title, body) = announced(&o, "");
        assert!(title.contains('3'));
        assert_eq!(body, t!("activity-unknown-subject").to_string());
    }

    #[test]
    fn the_eye_says_how_often() {
        assert_eq!(said(None), t!("list-not-opened").to_string());
        assert!(said(Some(Seen { opens: 3, last_at: 0 })).contains('3'));
    }
}
