//! Settings › Privacy › Open tracking: the pixel server's address (tegami-pixel) and the
//! secret shared with it. The address is saved as it is typed; the secret is saved off the
//! main thread (`crate::tracking`, the encrypted store) and never shown again.

use super::*;
use crate::tracking;
use settings_ai::field_box;

/// The fields of Open tracking, and whether a secret is saved, once read.
pub(super) struct TrackingPane {
    pub(super) server: Entity<TextInput>,
    /// A secret being typed; emptied once saved.
    pub(super) secret: Entity<TextInput>,
    secret_saved: Option<bool>,
    busy: bool,
}

impl TrackingPane {
    pub(super) fn new(server: Entity<TextInput>, secret: Entity<TextInput>, cx: &mut App) -> Self {
        let address = tracking::load().server;
        server.update(cx, |input, cx| input.set(address, usize::MAX, cx));
        TrackingPane {
            server,
            secret,
            secret_saved: None,
            busy: false,
        }
    }
}

impl SettingsWindow {
    /// The address, as typed.
    pub(super) fn tracking_server_changed(&mut self, cx: &mut Context<Self>) {
        let typed = self.tracking.server.read(cx).text().to_string();
        tracking::change(|s| s.server = typed);
    }

    /// Saves the secret typed, off the main thread, then empties the field.
    pub(super) fn tracking_save_secret(&mut self, cx: &mut Context<Self>) {
        let secret = self.tracking.secret.read(cx).text().trim().to_string();
        if secret.is_empty() {
            return;
        }
        self.tracking
            .secret
            .update(cx, |input, cx| input.set(String::new(), 0, cx));
        self.store_tracking_secret(secret, cx);
    }

    fn store_tracking_secret(&mut self, secret: String, cx: &mut Context<Self>) {
        self.tracking.busy = true;
        let saving = !secret.is_empty();
        cx.spawn(async move |this, cx| {
            let done = cx
                .background_executor()
                .spawn(async move { tracking::set_secret(&secret) })
                .await;
            this.update(cx, |this, cx| {
                this.tracking.busy = false;
                this.tracking.secret_saved = Some(done.is_ok() && saving);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Open tracking's card: the server's address, and its secret with Save (and Forget,
    /// once one is saved).
    pub(super) fn tracking_rows(&mut self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        // Whether a secret is saved, read once (the keychain may ask: off the main thread).
        if self.tracking.secret_saved.is_none() && !self.tracking.busy {
            self.tracking.busy = true;
            cx.spawn(async move |this, cx| {
                let saved = cx
                    .background_executor()
                    .spawn(async move { tracking::secret().is_some() })
                    .await;
                this.update(cx, |this, cx| {
                    this.tracking.busy = false;
                    this.tracking.secret_saved = Some(saved);
                    cx.notify();
                })
                .ok();
            })
            .detach();
        }
        let saved = self.tracking.secret_saved == Some(true);

        let server_label = setting!(
            Privacy,
            "tracking-server",
            "settings-tracking-server",
            "settings-tracking-server-detail",
            keywords = ["read receipt", "open tracking", "pixel", "activity"],
            // A text field is no stop to jump to: the secret's Save beside it is.
            target_id = |_| "tracking-secret-save".into()
        )
        .label();
        self.tracking
            .server
            .update(cx, |input, _| input.set_label(server_label.clone()));
        let server_focus = self.tracking.server.read(cx).focus_handle(cx);
        let server_row = stacked_row(
            t,
            &server_label,
            &t!("settings-tracking-server-detail"),
            field_box(t, false)
                .w_full()
                .child(self.tracking.server.clone())
                .child(self.stops.reveal_for(&server_focus, 9., t)),
        );

        let secret_label = setting!(
            Privacy,
            "tracking-secret",
            "settings-tracking-secret",
            "settings-tracking-secret-detail",
            keywords = ["read receipt", "open tracking", "token", "key"],
            target_id = |_| "tracking-secret-save".into()
        )
        .label();
        self.tracking
            .secret
            .update(cx, |input, _| input.set_label(secret_label.clone()));
        let secret_focus = self.tracking.secret.read(cx).focus_handle(cx);
        let detail = if saved {
            t!("settings-tracking-secret-saved")
        } else {
            t!("settings-tracking-secret-detail")
        };
        let secret_row = stacked_row(
            t,
            &secret_label,
            &detail,
            div()
                .flex()
                .items_center()
                .gap(dp(8.))
                .w_full()
                .child(
                    field_box(t, false)
                        .flex_1()
                        .min_w(dp(0.))
                        .child(self.tracking.secret.clone())
                        .child(self.stops.reveal_for(&secret_focus, 9., t)),
                )
                .child(
                    button(t, ButtonKind::Secondary, &t!("settings-tracking-save"), None)
                        .id("tracking-secret-save")
                        .a11y_button(t!("settings-tracking-save"))
                        .stop(self.stops.get("tracking-secret-save", cx), t)
                        .h(dp(34.))
                        .press_soft()
                        .on_click(cx.listener(|this, _, _, cx| this.tracking_save_secret(cx))),
                )
                .when(saved, |d| {
                    d.child(
                        button(t, ButtonKind::Ghost, &t!("settings-tracking-forget"), None)
                            .id("tracking-secret-forget")
                            .a11y_button(t!("settings-tracking-forget"))
                            .stop(self.stops.get("tracking-secret-forget", cx), t)
                            .h(dp(34.))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.store_tracking_secret(String::new(), cx)
                            })),
                    )
                }),
        );
        let title = setting!(
            Privacy,
            "tracking",
            "settings-tracking",
            keywords = ["read receipt", "open tracking", "activity"],
            target_id = |_| "tracking-secret-save".into()
        )
        .label();
        group(t, Some(&title), vec![server_row, secret_row])
    }
}
