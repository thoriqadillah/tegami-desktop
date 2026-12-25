//! Whether an email the user sent was opened: an eye on its row in the list, in the accent
//! colour once opened, muted until then. Only with a tracking server set up (Settings ›
//! Privacy › Open tracking), and only on rows the user wrote in: in Sent, or whose latest
//! message is theirs. A row stands for its thread's latest messages (`sent_ids`), so one
//! answered since still shows the user's email was opened.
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
                                let row = db.thread(&thread).ok()??;
                                Some((
                                    format!("acct:{account}:{thread}"),
                                    row.subject,
                                    row.participants,
                                ))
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
                        let (id, subject, to) = at.unwrap_or_else(|| {
                            let subject = opened.subject.clone().unwrap_or_default();
                            (opened.message_id.clone(), subject, String::new())
                        });
                        let (title, body) = announced(&opened, &subject, &to);
                        crate::notify::show(&id, &title, &body, this.settings.notify_sound);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// The bare Message-IDs to ask the server about for a row the user wrote in (in Sent,
    /// or its latest message theirs): its thread's latest few. Only tracked emails are on
    /// the server, so whichever of them it knows is one the user sent. Empty for others.
    pub(super) fn sent_ids(&self, m: &Mail) -> Vec<String> {
        /// Enough for a back-and-forth: the server takes 100 ids a request, for every row
        /// in view.
        const LATEST: usize = 5;
        let mine = self.mailbox.base() == View::Sent
            || m.cast.senders.first().is_some_and(|latest| {
                self.own_addresses(self.account_of(m))
                    .iter()
                    .any(|a| a.eq_ignore_ascii_case(&latest.address))
            });
        if !mine {
            return Vec::new();
        }
        let mut ids: Vec<String> = m
            .message_ids
            .iter()
            .rev()
            .take(LATEST)
            .chain(m.latest_message_id.as_ref())
            .map(|id| tracking::bare(id).to_string())
            .filter(|id| !id.is_empty())
            .collect();
        ids.sort();
        ids.dedup();
        ids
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
        let seen = together(self.sent_ids(m).iter().filter_map(|id| self.opens.seen.get(id)))?;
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

/// A row's answers together: every open of its emails, the latest last. `None` until the
/// server answered for one; `Some(None)` when none was opened.
fn together<'a>(answers: impl Iterator<Item = &'a Option<Seen>>) -> Option<Option<Seen>> {
    answers.fold(None, |all, answer| {
        Some(match (all.flatten(), *answer) {
            (Some(a), Some(b)) => Some(Seen {
                opens: a.opens + b.opens,
                last_at: a.last_at.max(b.last_at),
            }),
            (a, b) => a.or(b),
        })
    })
}

/// A new open's notification: its title, and "subject @ who" for its text: who opened it
/// when the server knows (each had their own copy), else who it went to (`to`, from the
/// copy on this computer).
fn announced(opened: &tracking::Opened, subject: &str, to: &str) -> (String, String) {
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
    let who = if opened.recipients.is_empty() {
        to.trim().to_string()
    } else {
        opened.recipients.join(", ")
    };
    let body = if who.is_empty() {
        subject
    } else {
        t!("opened-notify-by", subject = subject, who = who).to_string()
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
        let (title, body) = announced(&o, "Q4 plan", "Ana");
        assert_eq!(title, t!("opened-notify").to_string());
        assert_eq!(body, "Q4 plan @ sam@example.com");
        o.recipients.clear();
        // A shared pixel: who it went to, from the copy here.
        assert_eq!(announced(&o, "Q4 plan", "Ana, Bo").1, "Q4 plan @ Ana, Bo");
        assert_eq!(announced(&o, "Q4 plan", "").1, "Q4 plan");
        o.opens = 3;
        let (title, body) = announced(&o, "", "");
        assert!(title.contains('3'));
        assert_eq!(body, t!("activity-unknown-subject").to_string());
    }

    #[test]
    fn a_row_adds_up_its_emails_opens() {
        let opened = |opens, last_at| Some(Seen { opens, last_at });
        assert_eq!(together([].iter()), None);
        assert_eq!(together([None, None].iter()), Some(None));
        assert_eq!(
            together([opened(1, 5), None, opened(2, 9)].iter()),
            Some(opened(3, 9))
        );
    }

    #[test]
    fn the_eye_says_how_often() {
        assert_eq!(said(None), t!("list-not-opened").to_string());
        assert!(said(Some(Seen { opens: 3, last_at: 0 })).contains('3'));
    }
}
