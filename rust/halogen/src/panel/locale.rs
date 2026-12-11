//! The panel's locale, translations, time zone and formatting locale, fixed or per request.

use std::any::TypeId;
use std::borrow::Cow;
use std::sync::Arc;

use laravel::auth::Authenticatable;
use laravel::http::Request;
use serde::Serialize;

use super::Panel;
use crate::i18n;
use crate::panel_id::PanelId;
use crate::resource::BoxFuture;

/// Saves the locale that a logged-in user chose in the user menu with their own settings.
pub(crate) type BoxLocaleChanged<U> = Arc<dyn for<'a> Fn(&'a U, &'a str) -> BoxFuture<'a, ()> + Send + Sync>;

impl<U: Authenticatable + Serialize, I: PanelId> Panel<U, I> {
    /// Shows the panel in `locale`, a BCP 47 tag such as `vi` or `pt-BR`. It defaults to `en`, the
    /// locale of the messages that Halogen ships; another needs its messages from
    /// [`translations`](Self::translations), or the panel fails to boot. `<html lang dir>` follows the
    /// locale, and the catalog's `layout.direction` message sets the direction, `ltr` or `rtl`.
    pub fn locale(mut self, locale: impl Into<Cow<'static, str>>) -> Self {
        self.checks.sets("locale");
        self.locale = locale.into();
        self
    }

    /// Picks each request's locale, such as from the user's settings or the `Accept-Language`
    /// header. A request whose locale is `None`, or has no messages, gets the panel's
    /// [`locale`](Self::locale). A tag without messages of its own takes its language's, as `vi-VN`
    /// takes `vi`'s.
    ///
    /// ```ignore
    /// Panel::new(AdminPolicy::view_panel)
    ///     .translations("vi", include_str!("../../resources/lang/halogen/vi.json"))
    ///     .locale_with(|_request, user: Option<&User>| user.map(|user| user.locale.clone()))
    /// ```
    pub fn locale_with<F>(mut self, resolve: F) -> Self
    where
        F: Fn(&Request, Option<&U>) -> Option<String> + Send + Sync + 'static,
    {
        self.checks.sets("locale_with");
        self.locale_resolver = Some(Arc::new(resolve));
        self
    }

    /// Offers `locales` in the user menu, in this order, each named in its own language, as "Tiếng
    /// Việt" and "English": BCP 47 tags such as `vi` and `en`, the panel's own
    /// [`locale`](Self::locale) among them. A panel with one locale offers no choice.
    ///
    /// The user's choice keeps the page and its unsaved input. The browser keeps it, in a cookie of the
    /// panel's path, which the request's locale is read from when the panel has no
    /// [`locale_with`](Self::locale_with); one that does reads it with
    /// [`halogen::i18n::chosen_locale`](crate::i18n::chosen_locale), and saves a logged-in user's
    /// choice with [`on_locale_changed`](Self::on_locale_changed).
    ///
    /// ```ignore
    /// Panel::new(PortalPolicy::view_portal)
    ///     .locale("vi")
    ///     .locales(["vi", "en"])
    ///     .translations("vi", include_str!("../../resources/lang/halogen/vi.json"))
    /// ```
    ///
    /// The panel fails to boot when a locale isn't a language tag or has no messages, or when the
    /// locales leave out the panel's own.
    pub fn locales<L: Into<String>>(mut self, locales: impl IntoIterator<Item = L>) -> Self {
        let locales: Vec<String> = locales.into_iter().map(Into::into).collect();
        for locale in &locales {
            if let Some(problem) = i18n::tag_problem(locale) {
                self.checks.problem(format!("the panel's locales: {problem}"));
            }
        }
        Arc::make_mut(&mut self.translator).offer(locales);
        self
    }

    /// Saves the locale that a logged-in user chooses in the user menu with their own settings, which
    /// [`locale_with`](Self::locale_with) reads back, so that it follows them to another browser.
    ///
    /// ```ignore
    /// .locale_with(|request, user: Option<&User>| user.map(|user| user.locale.clone()).or_else(|| chosen_locale(request)))
    /// .on_locale_changed(|user: &User, locale| {
    ///     Box::pin(async move {
    ///         User::query().filter(User::id.eq(user.id)).update(User::locale.set(locale)).await?;
    ///         Ok(())
    ///     })
    /// })
    /// ```
    pub fn on_locale_changed<F>(mut self, save: F) -> Self
    where
        F: for<'a> Fn(&'a U, &'a str) -> BoxFuture<'a, ()> + Send + Sync + 'static,
    {
        self.checks.sets("on_locale_changed");
        self.locale_changed = Some(Arc::new(save));
        self
    }

    /// Adds `locale`'s messages, or rewords some of Halogen's: a JSON object from the keys of
    /// Halogen's `en` catalog to messages, such as `{ "resources.created": "Đã tạo." }`. A key
    /// that the object leaves out keeps its `en` message. Pass `en` to reword the English messages.
    ///
    /// The panel fails to boot when `locale` isn't a language tag, or `json` isn't an object of
    /// strings, or names a key that Halogen has no message for, as a misspelt key does.
    pub fn translations(mut self, locale: &str, json: &str) -> Self {
        if let Err(problem) = Arc::make_mut(&mut self.translator).add(locale, json) {
            self.checks.problem(problem);
        }
        self
    }

    /// Registers the application's catalog `C`, whose keys the builders take as labels, as
    /// `.label(Forge::StartsAt)`, and which `#[derive(halogen::i18n::Catalog)]` implements.
    ///
    /// The panel fails to boot when a locale of the panel, `en` or one that
    /// [`translations`](Self::translations) adds, has no messages in the catalog or lacks the message
    /// of one of its keys, and when the catalog's messages name a key that it doesn't declare.
    pub fn catalog<C: i18n::Catalog>(mut self) -> Self {
        if !self.catalogs.iter().any(|(catalog, _)| *catalog == TypeId::of::<C>()) {
            self.catalogs.push((TypeId::of::<C>(), i18n::catalog_problems::<C>));
        }
        self
    }

    /// Shows and reads dates in the IANA time zone `zone`, such as `Asia/Ho_Chi_Minh`, whatever the
    /// browser's: the date and time columns and entries, the date and time pickers that set no zone
    /// of their own, the days of the date filters and the timestamps of the exports. It defaults to
    /// UTC, the zone of laravel-rust's clock. A host's code reads the request's zone with
    /// [`halogen::i18n::timezone()`](crate::i18n::timezone).
    ///
    /// The panel fails to boot when `zone` isn't a zone of the IANA database.
    pub fn timezone(mut self, zone: impl Into<Cow<'static, str>>) -> Self {
        self.checks.sets("timezone");
        let zone = zone.into();
        if let Some(problem) = i18n::zone_problem(&zone) {
            self.checks.problem(format!("the panel's time zone: {problem}"));
        }
        self.timezone = zone;
        self
    }

    /// Picks the time zone of each logged-in user, such as from their settings. A user whose zone is
    /// `None`, or isn't a zone of the IANA database, and a guest get the panel's
    /// [`timezone`](Self::timezone).
    ///
    /// ```ignore
    /// Panel::new(AdminPolicy::view_panel)
    ///     .timezone("Asia/Ho_Chi_Minh")
    ///     .timezone_with(|user: &User| user.timezone.clone())
    /// ```
    pub fn timezone_with<F>(mut self, resolve: F) -> Self
    where
        F: Fn(&U) -> Option<String> + Send + Sync + 'static,
    {
        self.checks.sets("timezone_with");
        self.timezone_resolver = Some(Arc::new(resolve));
        self
    }

    /// Writes numbers, amounts of money and dates in the BCP 47 locale `locale`, such as `vi-VN`,
    /// apart from the locale of the panel's messages, as for a panel in English whose staff read
    /// Vietnamese numbers. Without it, a request writes them in its own locale, so that a `vi`
    /// request shows a fee as "2.500.000 ₫" and an `en` one as "₫2,500,000". The renderer passes it
    /// to every `Intl.NumberFormat` and `Intl.DateTimeFormat`, the number inputs read typed numbers
    /// in it, and a column, an entry, a stat or a chart may pin its own with `locale(..)`. Dates keep
    /// the panel's [`timezone`](Self::timezone). A host's code reads the request's with
    /// [`halogen::i18n::formatting_locale()`](crate::i18n::formatting_locale).
    ///
    /// The panel fails to boot when `locale` isn't a BCP 47 language tag, such as `vi_VN`.
    pub fn formatting_locale(mut self, locale: impl Into<Cow<'static, str>>) -> Self {
        self.checks.sets("formatting_locale");
        let locale = locale.into();
        if let Some(problem) = i18n::tag_problem(&locale) {
            self.checks.problem(format!("the panel's formatting locale: {problem}"));
        }
        self.formatting_locale = Some(locale);
        self
    }

    /// Picks each request's formatting locale, such as from the user's settings. A request whose
    /// locale is `None`, or isn't a BCP 47 language tag, gets the panel's
    /// [`formatting_locale`](Self::formatting_locale), or else the request's locale.
    ///
    /// ```ignore
    /// Panel::new(AdminPolicy::view_panel)
    ///     .formatting_locale_with(|_request, user: Option<&User>| user.and_then(|user| user.number_locale.clone()))
    /// ```
    pub fn formatting_locale_with<F>(mut self, resolve: F) -> Self
    where
        F: Fn(&Request, Option<&U>) -> Option<String> + Send + Sync + 'static,
    {
        self.checks.sets("formatting_locale_with");
        self.formatting_locale_resolver = Some(Arc::new(resolve));
        self
    }
}
