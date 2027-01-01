use std::borrow::Cow;
use std::sync::Arc;

use laravel::http::Request;

use super::{AnyPanel, Panel};
use crate::PanelUser;
use crate::form::TranslationDriver;
use crate::form::translatable::{self, ContentLocaleSpec};
use crate::i18n::{self, Label, Translator};
use crate::panel_id::PanelId;
use crate::resource::BoxFuture;

pub(crate) type BoxLocaleResolver<U> = Arc<dyn Fn(&Request, Option<&U>) -> Option<String> + Send + Sync>;
pub(crate) type BoxTimezoneResolver<U> = Arc<dyn Fn(&U) -> Option<String> + Send + Sync>;
pub(crate) type BoxPreferredLocale<U> = Arc<dyn Fn(&U) -> Option<String> + Send + Sync>;
pub(crate) type BoxLocaleChanged<U> = Arc<dyn for<'a> Fn(&'a U, &'a str) -> BoxFuture<'a, ()> + Send + Sync>;

pub(crate) struct Localization<U> {
    pub(crate) locale: Cow<'static, str>,
    pub(crate) locale_resolver: Option<BoxLocaleResolver<U>>,
    pub(crate) locale_changed: Option<BoxLocaleChanged<U>>,
    pub(crate) preferred_locale_resolver: Option<BoxPreferredLocale<U>>,
    pub(crate) translator: Arc<Translator>,
    pub(crate) timezone: Cow<'static, str>,
    pub(crate) timezone_resolver: Option<BoxTimezoneResolver<U>>,
    pub(crate) formatting_locale: Option<String>,
    pub(crate) formatting_locale_resolver: Option<BoxLocaleResolver<U>>,
    pub(crate) content_locales: Vec<ContentLocaleSpec>,
    pub(crate) translation_driver: Option<Arc<dyn TranslationDriver>>,
}

impl<U> Default for Localization<U> {
    fn default() -> Self {
        Self {
            locale: Cow::Borrowed(i18n::FALLBACK),
            locale_resolver: None,
            locale_changed: None,
            preferred_locale_resolver: None,
            translator: Arc::default(),
            timezone: Cow::Borrowed(i18n::UTC),
            timezone_resolver: None,
            formatting_locale: None,
            formatting_locale_resolver: None,
            content_locales: Vec::new(),
            translation_driver: None,
        }
    }
}

impl<U> Clone for Localization<U> {
    fn clone(&self) -> Self {
        Self {
            locale: self.locale.clone(),
            locale_resolver: self.locale_resolver.clone(),
            locale_changed: self.locale_changed.clone(),
            preferred_locale_resolver: self.preferred_locale_resolver.clone(),
            translator: Arc::clone(&self.translator),
            timezone: self.timezone.clone(),
            timezone_resolver: self.timezone_resolver.clone(),
            formatting_locale: self.formatting_locale.clone(),
            formatting_locale_resolver: self.formatting_locale_resolver.clone(),
            content_locales: self.content_locales.clone(),
            translation_driver: self.translation_driver.clone(),
        }
    }
}

impl<U> Localization<U> {
    /// The locale that `preferred_locale_with` gives `user`, or else `own`, their model's, if the panel has messages for
    /// it.
    pub(crate) fn preferred_locale(&self, user: &U, own: Option<String>) -> Option<String> {
        let offered = |locale: String| self.translator.negotiate(&locale).map(str::to_owned);
        self.preferred_locale_resolver
            .as_ref()
            .and_then(|resolve| resolve(user))
            .and_then(offered)
            .or_else(|| own.and_then(offered))
    }
}

impl<U: PanelUser, I: PanelId> Panel<U, I> {
    /// Shows the panel in `locale`, such as `vi` or `pt_BR`. Halogen ships `en` (the default) and `vi`. Another
    /// language takes its messages from the application's `lang` files, where `halogen:lang` writes them, or from
    /// [`translations`](Self::translations), and `halogen:doctor` reports one that has none.
    /// `<html lang dir>` follows the locale, and the `layout.direction` message sets the direction, `ltr` or
    /// `rtl`. The locale is the framework's too, so `lang::get!`, a mail and a job from the panel read in it.
    pub fn locale(mut self, locale: impl Into<Cow<'static, str>>) -> Self {
        self.checks.sets("locale");
        match i18n::tag_of(&locale.into()) {
            Ok(tag) => {
                Arc::make_mut(&mut self.localization.translator).declare(&tag);
                self.localization.locale = tag.into();
            }
            Err(problem) => self.checks.problem(format!("the panel's locale: {problem}")),
        }
        self
    }

    /// Picks each request's locale, such as from the user's settings or the `Accept-Language`
    /// header. A request whose locale is `None`, or has no messages, gets the panel's
    /// [`locale`](Self::locale). A tag without messages of its own takes its language's, as `vi-VN`
    /// takes `vi`'s.
    ///
    /// ```ignore
    /// Panel::new(AdminPolicy::view_panel)
    ///     .locale_with(|_request, user: Option<&User>| user.map(|user| user.locale.clone()))
    /// ```
    pub fn locale_with<F>(mut self, resolve: F) -> Self
    where
        F: Fn(&Request, Option<&U>) -> Option<String> + Send + Sync + 'static,
    {
        self.checks.sets("locale_with");
        self.localization.locale_resolver = Some(Arc::new(resolve));
        self
    }

    /// Offers `locales` in the user menu, in this order, each named in its own language, as "Tiếng
    /// Việt" and "English": languages such as `vi` and `pt_BR`, the panel's own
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
    /// ```
    ///
    /// The panel fails to boot when a locale isn't a language tag, or when the locales leave out the
    /// panel's own.
    pub fn locales<L: Into<String>>(mut self, locales: impl IntoIterator<Item = L>) -> Self {
        let mut offered = Vec::new();
        for locale in locales {
            match i18n::tag_of(&locale.into()) {
                Ok(tag) => offered.push(tag),
                Err(problem) => self.checks.problem(format!("the panel's locales: {problem}")),
            }
        }
        Arc::make_mut(&mut self.localization.translator).offer(offered);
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
        self.localization.locale_changed = Some(Arc::new(save));
        self
    }

    /// Adds `locale`'s messages, or rewords some of Halogen's: a JSON object from the keys of
    /// Halogen's `en` catalog to messages, such as `{ "resources.created": "Creado." }`.
    /// An omitted key keeps its translation in that locale, or else reads the application's `lang` files, by
    /// the message's English text, and then English.
    ///
    /// Two kinds of keys hold names of the application's own: `validation.attributes.<column>`, what
    /// the panel calls a column, and `activity.event.<event>`, what the activity log calls an event
    /// that the application records.
    ///
    /// The panel fails to boot when `locale` isn't a language tag, or `json` isn't an object of
    /// strings, or names another key that Halogen has no message for, as a misspelt key does.
    pub fn translations(mut self, locale: &str, json: &str) -> Self {
        if let Err(problem) = Arc::make_mut(&mut self.localization.translator).add(locale, json) {
            self.checks.problem(problem);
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
        self.localization.timezone = zone;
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
        self.localization.timezone_resolver = Some(Arc::new(resolve));
        self
    }

    /// Picks the locale of a user whom a notification or a mail goes to, as Laravel's `HasLocalePreference`:
    /// [`Notification::send_to_database`](crate::Notification::send_to_database) and
    /// [`broadcast`](crate::Notification::broadcast) word a notification in it, and the panel its [mails](crate::mail)
    /// and what a discussion tells them. A user whose locale is `None`, or isn't one that the panel has messages for,
    /// gets the current request's, and a discussion's reader the panel's [`locale`](Self::locale).
    ///
    /// ```ignore
    /// Panel::new(AdminPolicy::view_panel)
    ///     .preferred_locale_with(|user: &User| Some(user.locale.clone()))
    /// ```
    pub fn preferred_locale_with<F>(mut self, resolve: F) -> Self
    where
        F: Fn(&U) -> Option<String> + Send + Sync + 'static,
    {
        self.checks.sets("preferred_locale_with");
        self.localization.preferred_locale_resolver = Some(Arc::new(resolve));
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
    /// The panel fails to boot when `locale` isn't a language tag.
    pub fn formatting_locale(mut self, locale: impl Into<Cow<'static, str>>) -> Self {
        self.checks.sets("formatting_locale");
        match i18n::tag_of(&locale.into()) {
            Ok(tag) => self.localization.formatting_locale = Some(tag),
            Err(problem) => self.checks.problem(format!("the panel's formatting locale: {problem}")),
        }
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
        self.localization.formatting_locale_resolver = Some(Arc::new(resolve));
        self
    }

    /// Adds `locale`, such as `vi`, to the content locales that a
    /// [`translatable`](crate::form::TextInput::translatable) field keeps a value in, `pt_BR`'s under `pt-BR`, after those
    /// that came before it, labelled for the switcher at the top of the form in the reader's
    /// language: an editor may write Vietnamese in
    /// an English panel. The first is the one whose value an expression reads, and the one that a
    /// required field needs unless it names others. A form starts in the reader's own locale when
    /// the panel lists it, else in the first.
    ///
    /// ```ignore
    /// Panel::new(AdminPolicy::view_panel)
    ///     .content_locale("en", "English")
    ///     .content_locale("vi", "Vietnamese")
    /// ```
    ///
    /// The panel fails to boot when a locale isn't a BCP 47 tag, is named twice or has no label, and
    /// when a form has a translatable field and the panel names no content locale.
    pub fn content_locale(mut self, locale: impl Into<String>, label: impl Into<Label>) -> Self {
        self.localization.content_locales.push(ContentLocaleSpec {
            code: locale.into().replace('_', "-"),
            label: label.into(),
        });
        self
    }

    /// Reads and writes the values of the panel's translatable fields through `driver`, which a
    /// translations plugin gives over its package (see
    /// [`TranslationDriver`](crate::form::TranslationDriver)).
    ///
    /// The panel fails to boot when a form has a translatable field and the panel has no driver, and
    /// when the driver doesn't translate a translatable field's column.
    pub fn translation_driver(mut self, driver: impl TranslationDriver) -> Self {
        self.checks.sets("translation_driver");
        self.localization.translation_driver = Some(Arc::new(driver));
        self
    }
}

impl<U> AnyPanel<U> {
    /// Shares what the panel sets for every form with the request: its form defaults, and its
    /// content locales in the request's locale, with the one that the query string's `locale` asks
    /// its tables and infolists to show.
    pub(crate) async fn share_forms(&self, request: &laravel::http::Request) {
        self.layout.form_defaults.share();
        let asked = translatable::asked_locale(request.uri().query().unwrap_or_default());
        translatable::share(
            &self.localization.content_locales,
            asked.as_deref(),
            self.localization.translation_driver.as_ref(),
        )
        .await;
    }
}

impl<U: PanelUser> AnyPanel<U> {
    /// The words of the labels that the panel declares and each of its locales reads in English, by locale. A locale's
    /// file may translate words as they are, as "Blog" in Vietnamese.
    pub(crate) fn untranslated(&self) -> Vec<(String, Vec<String>)> {
        let translator = &self.localization.translator;
        let mut locales = translator.offered();
        locales.extend(translator.negotiate(&self.localization.locale));
        locales.sort_unstable();
        locales.dedup();
        locales
            .into_iter()
            .filter(|locale| *locale != i18n::FALLBACK)
            .map(|locale| {
                let kept = i18n::written(locale);
                let read = || i18n::in_locale(locale, || i18n::untranslated(|| self.read_labels()));
                let words = i18n::with_attributes(translator, locale, read);
                let words = words.into_iter().filter(|words| !kept.contains(words)).collect();
                (locale.to_owned(), words)
            })
            .filter(|(_, words): &(String, Vec<String>)| !words.is_empty())
            .collect()
    }

    fn read_labels(&self) {
        for resource in &self.resources {
            drop(resource.schema().declared());
            for lens in resource.navigation().lenses() {
                drop(resource.lens(lens.name()).map(|lens| lens.schema().declared()));
            }
            for manager in resource.schema().relation_managers() {
                manager.manager().title();
            }
        }
        for page in &self.pages {
            page.read_labels();
            if let Some(navigation) = page.navigation() {
                navigation.label.text();
                navigation.group.map(|group| group.text());
            }
        }
        for group in &self.navigation.groups {
            group.label.text();
        }
        for item in &self.navigation.items {
            item.label.text();
            item.group.as_ref().map(i18n::Label::text);
        }
        for item in self.navigation.user_menu_groups.iter().flatten() {
            item.label.text();
        }
    }
}

pub(crate) fn problems<U>(panel: &AnyPanel<U>) -> Vec<String> {
    let mut problems = Vec::new();
    problems.extend(panel.localization.translator.offer_problem(&panel.localization.locale));
    let mut translated = Vec::new();
    for resource in &panel.resources {
        let (slug, model) = (resource.identity().slug(), resource.identity().model());
        let fields = resource.schema().form_fields().into_iter();
        translated.extend(
            fields
                .filter(|field| field.is_translatable())
                .map(|field| translatable::Translated {
                    owner: format!("`{slug}`'s form"),
                    model,
                    name: field.name(),
                    required_locales: field.required_locales(),
                }),
        );
        translated.extend(
            resource
                .schema()
                .translatable_names()
                .into_iter()
                .map(|name| translatable::Translated {
                    owner: format!("`{slug}`'s table or infolist"),
                    model,
                    name,
                    required_locales: &[],
                }),
        );
        let driver = panel.localization.translation_driver.as_deref();
        problems.extend(
            resource
                .schema()
                .searched_related_translations()
                .into_iter()
                .filter(|(_, model, column)| driver.is_none_or(|driver| !driver.is_translatable(*model, column)))
                .map(|(name, ..)| {
                    format!(
                        "`{slug}` searches the JSON column `{name}`, which the panel's translation driver doesn't \
                         translate: declare it among the related model's translatable columns, or search another column"
                    )
                }),
        );
        if let Some(driver) = driver {
            let sorts = resource.schema().related_cursor_sorts().into_iter();
            problems.extend(
                sorts
                    .filter(|(_, model, column)| driver.is_translatable(*model, column))
                    .map(|(name, ..)| {
                        format!(
                            "`{slug}` can't sort by `{name}`: a cursor-paginated table can't sort by a translated \
                             column, which holds NULL in a locale without a value. Remove `sortable()`, or paginate by \
                             number"
                        )
                    }),
            );
        }
    }
    problems.extend(translatable::problems(
        &panel.localization.content_locales,
        panel.localization.translation_driver.as_deref(),
        &translated,
    ));
    problems
}
