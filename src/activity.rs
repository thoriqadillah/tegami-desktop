//! Activity: the sent emails that were opened (open tracking, `crate::tracking`), in a
//! card dropped from the list header's button, as Mailspring's. A page at a time from the
//! pixel server, the next asked for as the list nears its end; only the rows in view are
//! drawn (`uniform_list`). A click opens the email in the main window.

use super::*;
use crate::tracking::{self, Opened};
use gpui::{UniformListScrollHandle, uniform_list};
use nimbra_core::mailstore::MailStore;

pub(super) const ACTIVITY_WIDTH: f32 = 360.;
pub(super) const ACTIVITY_HEIGHT: f32 = 440.;
const ROW_H: f32 = 56.;
const HEAD_H: f32 = 40.;
/// The next page is asked for when this few rows are left below the ones in view.
const LOOKAHEAD: usize = 8;

/// Each account on, with its kept mail (missing for one not opened yet): where an opened
/// email's subject and recipients are looked up by its Message-ID. Disk only.
type Kept = Vec<(String, Option<Arc<MailStore>>)>;

/// An opened email, and what the account's kept mail says of it.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Item {
    pub(super) opened: Opened,
    pub(super) found: Option<Found>,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Found {
    pub(super) subject: String,
    /// Who it went to, as the list shows a sent conversation's people.
    pub(super) to: String,
}

pub(super) struct Activity {
    owner: gpui::WeakEntity<Nimbra>,
    kept: Kept,
    pub(super) items: Vec<Item>,
    /// Where the next page starts, while there is one.
    next: Option<u32>,
    pub(super) loading: bool,
    pub(super) error: Option<tracking::Error>,
    /// Counts the reloads from the top: a page asked for before one is dropped.
    generation: u64,
    scroll: UniformListScrollHandle,
}

impl Activity {
    pub(super) fn new(owner: gpui::WeakEntity<Nimbra>) -> Self {
        Activity {
            owner,
            kept: Vec::new(),
            items: Vec::new(),
            next: None,
            loading: false,
            error: None,
            generation: 0,
            scroll: UniformListScrollHandle::new(),
        }
    }

    /// From the top again, as the card opens. What was shown stays until the first page
    /// comes, so a reopened card is not empty while it loads.
    pub(super) fn reload(&mut self, kept: Kept, cx: &mut Context<Self>) {
        self.kept = kept;
        self.generation += 1;
        self.next = None;
        self.loading = false;
        self.fetch(1, cx);
    }

    /// The page after the last, if there is one and none is on its way.
    fn load_more(&mut self, cx: &mut Context<Self>) {
        if self.loading || self.error.is_some() {
            return;
        }
        if let Some(next) = self.next {
            self.fetch(next, cx);
        }
    }

    fn fetch(&mut self, page: u32, cx: &mut Context<Self>) {
        self.loading = true;
        let first = page == 1;
        let generation = self.generation;
        let kept = self.kept.clone();
        cx.spawn(async move |this, cx| {
            let page = cx
                .background_spawn(async move {
                    tracking::activity(page).map(|page| {
                        let items = page
                            .items
                            .into_iter()
                            .map(|opened| Item {
                                found: look_up(&opened.message_id, &kept),
                                opened,
                            })
                            .collect::<Vec<_>>();
                        (items, page.next)
                    })
                })
                .await;
            this.update(cx, |this, cx| {
                if this.generation != generation {
                    return;
                }
                this.loading = false;
                match page {
                    Ok((items, next)) => {
                        this.error = None;
                        this.take_page(items, next, first);
                    }
                    Err(e) => this.error = Some(e),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// A page in: the first replaces what was shown, a later one goes after it. An email
    /// opened again since moves up a page, so one already listed is not listed twice.
    pub(super) fn take_page(&mut self, items: Vec<Item>, next: Option<u32>, first: bool) {
        if first {
            self.items.clear();
            self.scroll.scroll_to_item(0, gpui::ScrollStrategy::Top);
        }
        for item in items {
            if !self
                .items
                .iter()
                .any(|i| i.opened.message_id == item.opened.message_id)
            {
                self.items.push(item);
            }
        }
        self.next = next;
    }

    fn open(&self, message_id: String, cx: &mut Context<Self>) {
        self.owner
            .update(cx, |owner, cx| owner.open_opened(message_id, cx))
            .ok();
    }

    fn set_up(&self, cx: &mut Context<Self>) {
        self.owner
            .update(cx, |owner, cx| {
                owner.close_menu_window(cx);
                owner.open_settings_on(Some(settings_window::Tab::Privacy), None, cx);
            })
            .ok();
    }
}

/// The email with this Message-ID in an account's kept mail: its subject and people.
fn look_up(message_id: &str, kept: &Kept) -> Option<Found> {
    kept.iter().find_map(|(_, db)| {
        let db = db.as_ref()?;
        let thread = db.find_message(message_id).ok()??;
        let row = db.thread(&thread).ok()??;
        Some(Found {
            subject: row.subject,
            to: row.participants,
        })
    })
}

/// "3:42 PM", "Yesterday", "Oct 15": when an email was last opened, as the list says times.
pub(super) fn when_label(timestamp_ms: i64) -> String {
    use chrono::{Local, TimeZone};
    let Some(when) = Local.timestamp_millis_opt(timestamp_ms).single() else {
        return String::new();
    };
    crate::when::Age::of(when, Local::now(), crate::when::week_start()).label(when)
}

/// What a row says of who opened it: the recipients the server names (each had their own
/// copy), else who it went to, else nothing to say.
fn who(item: &Item) -> String {
    if !item.opened.recipients.is_empty() {
        item.opened.recipients.join(", ")
    } else if let Some(found) = &item.found
        && !found.to.is_empty()
    {
        found.to.clone()
    } else {
        t!("activity-someone").to_string()
    }
}

impl Render for Activity {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dark = self
            .owner
            .read_with(cx, |owner, _| owner.dark)
            .unwrap_or(true);
        let t = Theme::of(dark);
        let head = div()
            .flex()
            .flex_none()
            .items_center()
            .h(dp(HEAD_H))
            .px(dp(14.))
            .border_b_1()
            .border_color(t.border)
            .font_weight(gpui::FontWeight::SEMIBOLD)
            .child(t!("activity-title"));
        let body = if self.items.is_empty() {
            let (text, set_up) = match self.error {
                Some(tracking::Error::NotSetUp) => (t!("activity-not-set-up"), true),
                Some(tracking::Error::Refused) => (t!("activity-refused"), true),
                Some(tracking::Error::Failed) => (t!("activity-failed"), false),
                None if self.loading => (t!("activity-loading"), false),
                None => (t!("activity-empty"), false),
            };
            div()
                .id("activity-empty")
                .flex()
                .flex_col()
                .flex_1()
                .items_center()
                .justify_center()
                .gap(dp(10.))
                .px(dp(24.))
                .text_center()
                .text_color(t.text3)
                .child(
                    div()
                        .id("activity-message")
                        .role(gpui::Role::Label)
                        .aria_label(text.clone())
                        .child(text),
                )
                .when(set_up, |d| {
                    d.child(
                        div()
                            .id("activity-set-up")
                            .role(gpui::Role::Button)
                            .aria_label(t!("activity-set-up"))
                            .px(dp(12.))
                            .py(dp(5.))
                            .rounded(dp(7.))
                            .border_1()
                            .border_color(t.border_strong)
                            .text_color(t.text)
                            .cursor_pointer()
                            .hover(|s| s.bg(t.hover))
                            .child(t!("activity-set-up"))
                            .on_click(cx.listener(|this, _, _, cx| this.set_up(cx))),
                    )
                })
                .into_any_element()
        } else {
            // One more row at the end while a page is on its way or could not come.
            let footer = self.loading || self.error.is_some();
            let count = self.items.len() + usize::from(footer);
            let list = uniform_list(
                "activity-rows",
                count,
                cx.processor(move |this, range: std::ops::Range<usize>, _, cx| {
                    if range.end + LOOKAHEAD >= this.items.len() {
                        this.load_more(cx);
                    }
                    range
                        .map(|i| match this.items.get(i) {
                            Some(item) => row(&t, i, item, cx).into_any_element(),
                            None => footer_row(&t, this.error.is_some(), cx).into_any_element(),
                        })
                        .collect()
                }),
            )
            .track_scroll(&self.scroll)
            .size_full();
            div()
                .id("activity-list")
                .role(gpui::Role::List)
                .aria_label(t!("activity-title"))
                .flex_1()
                .w_full()
                .min_h(dp(0.))
                .child(list)
                .into_any_element()
        };
        let _ = window;
        div()
            .flex()
            .flex_col()
            .w(dp(ACTIVITY_WIDTH))
            .h(dp(ACTIVITY_HEIGHT))
            .rounded(dp(12.))
            .bg(t.raised)
            .border_1()
            .border_color(t.border_strong)
            .shadow(popup_shadows(&t))
            .overflow_hidden()
            .font_family(crate::theme::SANS)
            .text_size(dp(13.))
            .line_height(dp(18.))
            .text_color(t.text)
            .child(head)
            .child(body)
    }
}

fn row(t: &Theme, i: usize, item: &Item, cx: &mut Context<Activity>) -> impl IntoElement {
    let opens = item.opened.opens;
    let subject = item
        .found
        .as_ref()
        .map(|f| f.subject.clone())
        .filter(|s| !s.is_empty())
        // Not on this computer: the subject the pixel was signed with.
        .or_else(|| item.opened.subject.clone())
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| t!("activity-unknown-subject").to_string());
    let who = who(item);
    let when = when_label(item.opened.last_at);
    let count = if opens == 1 {
        t!("activity-one-open").to_string()
    } else {
        t!("activity-opens", count = opens).to_string()
    };
    let id = item.opened.message_id.clone();
    let line = |d: Div| {
        d.min_w(dp(0.))
            .overflow_hidden()
            .whitespace_nowrap()
            .text_ellipsis()
    };
    div()
        .id(("activity-row", i))
        .role(gpui::Role::ListItem)
        .aria_label(SharedString::from(format!("{subject}, {who}, {count}, {when}")))
        .w_full()
        .h(dp(ROW_H))
        .flex()
        .gap(dp(10.))
        .px(dp(14.))
        .py(dp(9.))
        .border_b_1()
        .border_color(t.border)
        .cursor_pointer()
        .hover(|s| s.bg(t.hover))
        .on_click(cx.listener(move |this, _, _, cx| this.open(id.clone(), cx)))
        .child(
            div()
                .flex_none()
                .pt(dp(1.))
                .child(crate::ui::icon("eye", 15., t.violet)),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w(dp(0.))
                .child(
                    div()
                        .flex()
                        .gap(dp(8.))
                        .child(line(div().flex_1().font_weight(gpui::FontWeight::SEMIBOLD)).child(who))
                        .child(div().flex_none().text_color(t.text3).text_size(dp(12.)).child(when)),
                )
                .child(
                    div()
                        .flex()
                        .gap(dp(8.))
                        .text_color(t.text2)
                        .child(line(div().flex_1()).child(subject))
                        .child(div().flex_none().text_color(t.text3).text_size(dp(12.)).child(count)),
                ),
        )
}

fn footer_row(t: &Theme, failed: bool, cx: &mut Context<Activity>) -> impl IntoElement {
    div()
        .id("activity-footer")
        .w_full()
        .h(dp(ROW_H))
        .flex()
        .items_center()
        .justify_center()
        .text_color(t.text3)
        .when(!failed, |d| d.child(t!("activity-loading")))
        .when(failed, |d| {
            d.cursor_pointer()
                .hover(|s| s.bg(t.hover))
                .role(gpui::Role::Button)
                .aria_label(t!("activity-try-again"))
                .child(t!("activity-try-again"))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.error = None;
                    this.load_more(cx);
                    cx.notify();
                }))
        })
}

impl Nimbra {
    /// The Activity card's list, made the first time and kept, so a reopened card shows
    /// what it had while it reloads.
    pub(super) fn activity_list(&mut self, cx: &mut Context<Self>) -> Entity<Activity> {
        let kept: Kept = self
            .settings
            .accounts
            .iter()
            .filter(|account| !self.settings.is_off(&account.id))
            .map(|account| (account.id.clone(), self.db_of(&account.id)))
            .collect();
        let owner = cx.weak_entity();
        let list = self
            .activity
            .get_or_insert_with(|| cx.new(|_| Activity::new(owner)))
            .clone();
        list.update(cx, |list, cx| list.reload(kept, cx));
        list
    }

    /// Opens an opened email in the main window: as a search for its Message-ID, which
    /// shows it at once and keeps it listed even where the search does not find it (an
    /// account other than Gmail's). Looked for as a link is (`message_links::find`): kept
    /// mail first, then each account's server.
    pub(super) fn open_opened(&mut self, message_id: String, cx: &mut Context<Self>) {
        self.close_menu_window(cx);
        let places = self.link_places();
        cx.spawn(async move |this, cx| {
            let id = message_id.clone();
            let found = cx
                .background_spawn(async move { super::message_links::find(&id, &places) })
                .await;
            this.update(cx, |this, cx| {
                match found {
                    Some(row) => {
                        if let Some(account) = row.account.clone() {
                            this.show_space_of(&account, cx);
                        }
                        let bare = message_id.trim_matches(|c| c == '<' || c == '>');
                        this.search_for(&format!("rfc822msgid:{bare}"), Some(Mail::from(row)), cx);
                    }
                    None => this.tell_failure(t!("system-link-not-found")),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(id: &str) -> Item {
        Item {
            opened: Opened {
                message_id: id.into(),
                opens: 1,
                first_at: 1,
                last_at: 1,
                recipients: Vec::new(),
                subject: None,
            },
            found: None,
        }
    }

    fn ids(list: &Activity) -> Vec<&str> {
        list.items.iter().map(|i| i.opened.message_id.as_str()).collect()
    }

    #[gpui::test]
    fn pages_append_and_a_first_page_replaces(cx: &mut gpui::TestAppContext) {
        let list = cx.new(|_| Activity::new(gpui::WeakEntity::new_invalid()));
        list.update(cx, |list, _| {
            list.take_page(vec![item("a"), item("b")], Some(2), true);
            // An email opened again since moved up to this page: listed once.
            list.take_page(vec![item("b"), item("c")], None, false);
            assert_eq!(ids(list), ["a", "b", "c"]);
            assert_eq!(list.next, None);
            list.take_page(vec![item("z")], None, true);
            assert_eq!(ids(list), ["z"]);
        });
    }

    #[test]
    fn a_row_names_the_openers_else_the_recipients() {
        let mut it = item("a");
        it.found = Some(Found {
            subject: "Hi".into(),
            to: "Ana, Bo".into(),
        });
        assert_eq!(who(&it), "Ana, Bo");
        it.opened.recipients = vec!["ana@x.com".into()];
        assert_eq!(who(&it), "ana@x.com");
    }
}
