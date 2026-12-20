use std::any::TypeId;
use std::borrow::Cow;
use std::sync::Arc;

use laravel::http::Request;

use super::{AnyPanel, Panel};
use crate::PanelUser;
use crate::form::TranslationDriver;
use crate::form::translatable::{self, ContentLocaleSpec};
use crate::i18n::{self, CatalogTranslations, Label, Translator};
use crate::panel_id::PanelId;
use crate::resource::BoxFuture;

pub(crate) type BoxLocaleResolver<U> = Arc<dyn Fn(&Request, Option<&U>) -> Option<String> + Send + Sync>;
pub(crate) type BoxTimezoneResolver<U> = Arc<dyn Fn(&U) -> Option<String> + Send + Sync>;
pub(crate) type BoxPreferredLocale<U> = Arc<dyn Fn(&U) -> Option<String> + Send + Sync>;
pub(crate) type BoxLocaleChanged<U> = Arc<dyn for<'a> Fn(&'a U, &'a str) -> BoxFuture<'a, ()> + Send + Sync>;

/// A catalog that the panel registered: `plugin` names the plugin whose `register` did, whose catalog needs
/// `en` alone, since a plugin can't know the locales of the panels that install it.
#[derive(Clone)]
pub(crate) struct RegisteredCatalog {
    catalog: TypeId,
    check: i18n::CatalogCheck,
    plugin: Option<&'static str>,
}

pub(crate) struct Localization<U> {
    pub(crate) locale: Cow<'static, str>,
    pub(crate) locale_resolver: Option<BoxLocaleResolver<U>>,
    pub(crate) locale_changed: Option<BoxLocaleChanged<U>>,
    pub(crate) preferred_locale_resolver: Option<BoxPreferredLocale<U>>,
    pub(crate) translator: Arc<Translator>,
    translation_locales: Vec<String>,
    pub(crate) catalogs: Vec<RegisteredCatalog>,
    pub(crate) catalog_translations: Arc<CatalogTranslations>,
    pub(crate) timezone: Cow<'static, str>,
    pub(crate) timezone_resolver: Option<BoxTimezoneResolver<U>>,
    pub(crate) formatting_locale: Option<Cow<'static, str>>,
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
            translation_locales: Vec::new(),
            catalogs: Vec::new(),
            catalog_translations: Arc::default(),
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
            translation_locales: self.translation_locales.clone(),
            catalogs: self.catalogs.clone(),
            catalog_translations: Arc::clone(&self.catalog_translations),
            timezone: self.timezone.clone(),
            timezone_resolver: self.timezone_resolver.clone(),
            formatting_locale: self.formatting_locale.clone(),
            formatting_locale_resolver: self.formatting_locale_resolver.clone(),
            content_locales: self.content_locales.clone(),
            translation_driver: self.translation_driver.clone(),
        }
    }
}

impl<U: PanelUser, I: PanelId> Panel<U, I> {
    /// Shows the panel in `locale`, a BCP 47 tag such as `vi` or `pt-BR`. Halogen ships `en` (the
    /// default) and `vi`. Other languages need messages from
    /// [`translations`](Self::translations), or the panel fails to boot. `<html lang dir>` follows the
    /// locale, and the catalog's `layout.direction` message sets the direction, `ltr` or `rtl`.
    pub fn locale(mut self, locale: impl Into<Cow<'static, str>>) -> Self {
        self.checks.sets("locale");
        self.localization.locale = locale.into();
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
        Arc::make_mut(&mut self.localization.translator).offer(locales);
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
    /// Omitted keys keep their translation in that locale or fall back to English.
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
        } else {
            self.localization.translation_locales.push(locale.to_owned());
        }
        self
    }

    /// Registers the application's catalog `C`, whose keys the builders take as labels, as
    /// `.label(Forge::StartsAt)`, and which `#[derive(halogen::i18n::Catalog)]` implements.
    ///
    /// The catalog needs `en` and each locale set by [`locale`](Self::locale),
    /// [`locales`](Self::locales) or [`translations`](Self::translations).
    /// The panel fails to boot when a required locale is missing, when a locale that
    /// the catalog holds lacks the message of one of its keys, and when the catalog's messages name a
    /// key that it doesn't declare. A catalog that a plugin registers from its
    /// [`register`](crate::Plugin::register) needs `en` alone: in a locale that it lacks, its keys
    /// read in `en`.
    pub fn catalog<C: i18n::Catalog>(mut self) -> Self {
        let plugin = self.checks.plugin();
        let catalogs = &mut self.localization.catalogs;
        match catalogs
            .iter_mut()
            .find(|registered| registered.catalog == TypeId::of::<C>())
        {
            Some(registered) if plugin.is_none() => registered.plugin = None,
            Some(_) => {}
            None => catalogs.push(RegisteredCatalog {
                catalog: TypeId::of::<C>(),
                check: i18n::catalog_problems::<C>,
                plugin,
            }),
        }
        self
    }

    /// Gives the catalog `C`, such as a plugin's, the messages of `locale` that the application keeps, as Laravel
    /// keeps a package's in `lang/vendor/<package>/<locale>.json`, in this panel alone: a locale that the catalog
    /// lacks, or the rewording of some of its messages, which its keys, its labels and its counted messages read
    /// before its own, in the panel's requests and the jobs that they queue.
    ///
    /// ```ignore
    /// Panel::new(AdminPolicy::view_panel)
    ///     .plugin::<StockAlerts>()
    ///     .catalog_translations::<StockAlertsText>("vi", include_str!("../../lang/vendor/stock-alerts/vi.json"))
    /// ```
    ///
    /// The panel fails to boot when `locale` isn't a language tag, when `json` isn't an object of messages or names
    /// a key that the catalog doesn't declare, when the panel doesn't register the catalog, and when one of the
    /// panel's locales still lacks a message of a catalog that the application registers.
    pub fn catalog_translations<C: i18n::Catalog>(mut self, locale: &str, json: &str) -> Self {
        if let Err(problem) = Arc::make_mut(&mut self.localization.catalog_translations).add::<C>(locale, json) {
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

    /// Picks the locale of a user whom a notification goes to, outside their own requests, as Laravel's
    /// `HasLocalePreference`: [`Notification::send_to_database`](crate::Notification::send_to_database) and
    /// [`broadcast`](crate::Notification::broadcast) word a notification in it. A user whose locale is `None`, or
    /// isn't one that the panel has messages for, gets the current request's.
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
    /// The panel fails to boot when `locale` isn't a BCP 47 language tag, such as `vi_VN`.
    pub fn formatting_locale(mut self, locale: impl Into<Cow<'static, str>>) -> Self {
        self.checks.sets("formatting_locale");
        let locale = locale.into();
        if let Some(problem) = i18n::tag_problem(&locale) {
            self.checks.problem(format!("the panel's formatting locale: {problem}"));
        }
        self.localization.formatting_locale = Some(locale);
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

    /// Adds `locale`, a BCP 47 tag such as `vi`, to the content locales that a
    /// [`translatable`](crate::form::TextInput::translatable) field keeps a value in, after those
    /// that came before it, labelled for the switcher at the top of the form as words or a key of
    /// the application's catalog, read in the reader's language: an editor may write Vietnamese in
    /// an English panel. The first is the one whose value an expression reads, and the one that a
    /// required field needs unless it names others. A form starts in the reader's own locale when
    /// the panel lists it, else in the first.
    ///
    /// ```ignore
    /// Panel::new(AdminPolicy::view_panel)
    ///     .content_locale("en", Forge::English)
    ///     .content_locale("vi", Forge::Vietnamese)
    /// ```
    ///
    /// The panel fails to boot when a locale isn't a BCP 47 tag, is named twice or has no label, and
    /// when a form has a translatable field and the panel names no content locale.
    pub fn content_locale(mut self, locale: impl Into<String>, label: impl Into<Label>) -> Self {
        self.localization.content_locales.push(ContentLocaleSpec {
            code: locale.into(),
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
    /// Runs `work`, the panel's request or a job that it queued, with the panel's
    /// [`catalog_translations`](Panel::catalog_translations).
    pub(crate) fn translating<F: Future>(&self, work: F) -> impl Future<Output = F::Output> + use<U, F> {
        i18n::translating(Arc::clone(&self.localization.catalog_translations), work)
    }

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

pub(crate) fn problems<U>(panel: &AnyPanel<U>) -> Vec<String> {
    let mut problems = Vec::new();
    problems.extend(
        panel
            .localization
            .translator
            .locale_problems(&panel.localization.locale),
    );
    // Application labels cover the panel's configured languages, even when core ships more.
    let translator = &panel.localization.translator;
    let mut locales = vec![i18n::FALLBACK];
    locales.extend(translator.negotiate(&panel.localization.locale));
    locales.extend(translator.offered());
    locales.extend(
        panel
            .localization
            .translation_locales
            .iter()
            .filter_map(|tag| translator.negotiate(tag)),
    );
    locales.sort_unstable();
    locales.dedup();
    let translations = &panel.localization.catalog_translations;
    for registered in &panel.localization.catalogs {
        let translated = translations.of(registered.catalog);
        match registered.plugin {
            None => problems.extend((registered.check)(&locales, translated)),
            Some(plugin) => problems.extend(
                (registered.check)(&[i18n::FALLBACK], translated)
                    .into_iter()
                    .map(|problem| format!("the `{plugin}` plugin: {problem}")),
            ),
        }
    }
    problems.extend(translations.unregistered(|catalog| {
        panel
            .localization
            .catalogs
            .iter()
            .any(|registered| registered.catalog == catalog)
    }));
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
    }
    problems.extend(translatable::problems(
        &panel.localization.content_locales,
        panel.localization.translation_driver.as_deref(),
        &translated,
    ));
    problems
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::panel::tests::User;

    #[test]
    fn a_catalog_key_missing_from_a_locale_that_the_catalog_holds_fails_the_boot_once() {
        use std::sync::LazyLock;

        use crate::i18n::{Catalog, Messages};
        use crate::renderer::fixture::Fixture;

        #[derive(Clone, Copy)]
        enum Desk {
            Newsroom,
        }

        impl Catalog for Desk {
            const KEYS: &'static [Self] = &[Self::Newsroom];
            const LOCALES: &'static [(&'static str, &'static str)] =
                &[("en", r#"{ "newsroom": "Newsroom" }"#), ("vi", "{}")];

            fn key(self) -> &'static str {
                "newsroom"
            }

            fn messages() -> &'static Messages {
                static MESSAGES: LazyLock<Messages> = LazyLock::new(|| Messages::new(Desk::LOCALES));
                &MESSAGES
            }
        }

        let panel = || {
            Panel::new(crate::any_user::<User>)
                .renderer::<Fixture>()
                .catalog::<Desk>()
                .catalog::<Desk>()
        };
        for panel in [panel(), panel().translations("vi", "{}")] {
            assert_eq!(
                panel.check().unwrap_err().problems,
                ["the `Desk` catalog's `vi` messages lack `newsroom`"],
                "once, however often the catalog is registered, whether or not the panel shows `vi`"
            );
        }
    }

    #[derive(Clone, Copy)]
    enum Byline {
        Desk,
    }

    impl crate::i18n::Catalog for Byline {
        const KEYS: &'static [Self] = &[Self::Desk];
        const LOCALES: &'static [(&'static str, &'static str)] = &[("en", r#"{ "desk": "Desk" }"#)];

        fn key(self) -> &'static str {
            "desk"
        }

        fn messages() -> &'static crate::i18n::Messages {
            static MESSAGES: std::sync::LazyLock<crate::i18n::Messages> =
                std::sync::LazyLock::new(|| crate::i18n::Messages::new(Byline::LOCALES));
            &MESSAGES
        }
    }

    /// A plugin that words its elements from a catalog of `en` alone.
    #[derive(Default)]
    struct Bylines;

    impl crate::Plugin<User> for Bylines {
        const ID: &'static str = "bylines";
        const SCHEMA: u32 = crate::schema::VERSION;
        type Config = ();

        fn register(&self, panel: Panel<User>, _config: &()) -> Panel<User> {
            panel.catalog::<Byline>()
        }
    }

    fn application() -> laravel::Application {
        laravel::Application::configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .create()
    }

    #[laravel::test(app = application)]
    fn a_plugins_catalog_needs_en_alone_and_reads_in_en_where_it_lacks_the_locale(_app: laravel::Application) {
        use crate::renderer::fixture::Fixture;

        let panel = || Panel::new(crate::any_user::<User>).renderer::<Fixture>().locale("vi");
        assert!(
            Panel::new(crate::any_user::<User>)
                .renderer::<Fixture>()
                .catalog::<Byline>()
                .check()
                .is_ok()
        );
        assert!(panel().plugin::<Bylines>().with_plugins(None).check().is_ok());
        assert_eq!(
            panel()
                .catalog::<Byline>()
                .plugin::<Bylines>()
                .with_plugins(None)
                .check()
                .unwrap_err()
                .problems,
            ["the `Byline` catalog has no `vi` messages, a locale of the panel: add them to its `#[catalog(..)]`"],
            "the application's own catalog needs each of the panel's locales"
        );
        crate::i18n::set_locale("vi");
        assert_eq!(crate::i18n::Label::from(Byline::Desk).text(), "Desk");
    }

    #[laravel::test(app = application)]
    async fn the_hosts_translations_of_a_plugins_catalog_come_first_in_the_panel_and_are_checked(
        _app: laravel::Application,
    ) {
        use crate::renderer::fixture::Fixture;

        let panel = || Panel::new(crate::any_user::<User>).renderer::<Fixture>().locale("vi");
        let translated = panel()
            .plugin::<Bylines>()
            .catalog_translations::<Byline>("vi", r#"{ "desk": "Bàn biên tập" }"#)
            .with_plugins(None);
        assert!(translated.check().is_ok());
        crate::i18n::set_locale("vi");
        let desk = || crate::i18n::Label::from(Byline::Desk).text();
        assert_eq!(translated.translating(async { desk() }).await, "Bàn biên tập");
        assert_eq!(desk(), "Desk", "outside the panel's work, the catalog's own");
        assert_eq!(
            panel()
                .plugin::<Bylines>()
                .catalog_translations::<Byline>("vi", r#"{ "dsk": "Bàn" }"#)
                .with_plugins(None)
                .check()
                .unwrap_err()
                .problems,
            [
                "the `bylines` plugin: the panel's `vi` translations of the `Byline` catalog name keys that it doesn't \
                 declare: `dsk`"
            ]
        );
        assert_eq!(
            panel()
                .catalog_translations::<Byline>("vi", r#"{ "desk": "Bàn" }"#)
                .check()
                .unwrap_err()
                .problems,
            [
                "the `Byline` catalog's `vi` translations are for a catalog that the panel doesn't register: add it \
                 with `Panel::catalog`"
            ]
        );
        assert!(
            panel()
                .catalog::<Byline>()
                .catalog_translations::<Byline>("vi", r#"{ "desk": "Bàn" }"#)
                .check()
                .is_ok(),
            "the application's own catalog takes the panel's locale from the host's translations"
        );
    }
}
