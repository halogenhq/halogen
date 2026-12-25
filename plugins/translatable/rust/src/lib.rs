//! The Translatable plugin of Halogen panels: the panel's translatable fields, columns and entries
//! read and write their values through [`spatie-laravel-translatable`](spatie_translatable), so
//! each locale's value goes through the model's own mutator, accessor and fallback, and Spatie's
//! `TranslationHasBeenSetEvent` reaches the application's listeners.
//!
//! The panel names its content locales, and the plugin the models whose
//! [`HasTranslations`](spatie_translatable::HasTranslations) columns it translates:
//!
//! ```ignore
//! use halogen_translatable::Translatable;
//!
//! Panel::new(AdminPolicy::view_panel)
//!     .content_locale("en", "English")
//!     .content_locale("vi", "Tiếng Việt")
//!     .plugin_with(Translatable::new().model::<Meetup>())
//! ```
//!
//! The plugin brings Spatie's service provider, with its settings, so the application doesn't list
//! it.

use std::any::{TypeId, type_name};
use std::marker::PhantomData;
use std::sync::{Arc, OnceLock};

use halogen::custom::BoxFuture;
use halogen::form::{Translation, TranslationDriver};
use halogen::{ErasedRecord, Panel, PanelId, PanelUser, Plugin};
use laravel::config::{Config, Env};
use laravel::container::{Container, Registrar};
use laravel::foundation::{Providers, ServiceProvider};
use serde_json::Value;
pub use spatie_translatable;
use spatie_translatable::{HasTranslations, Translatable as Settings};

/// The panel's translation driver over `spatie-laravel-translatable`, for the models that
/// [`model`](Self::model) names. The default value translates no model.
#[derive(Clone, Default)]
pub struct Translatable {
    models: Vec<Arc<dyn Translates>>,
}

impl Translatable {
    /// The plugin, which translates no model yet.
    pub fn new() -> Self {
        Self::default()
    }

    /// Translates the columns that `M` declares in
    /// [`TRANSLATABLE`](HasTranslations::TRANSLATABLE) and
    /// [`ADDITIONAL_TRANSLATABLE`](HasTranslations::ADDITIONAL_TRANSLATABLE).
    pub fn model<M: HasTranslations + Clone + Send + Sync + 'static>(mut self) -> Self {
        self.models.push(Arc::new(Of::<M>(PhantomData)));
        self
    }
}

impl<U: PanelUser, P: PanelId> Plugin<U, P> for Translatable {
    const ID: &'static str = "translatable";
    const SCHEMA: u32 = 1;
    const VERSION: Option<&'static str> = Some(env!("CARGO_PKG_VERSION"));
    type Config = ();

    fn providers(&self, providers: &mut Providers) {
        providers.add(Spatie(spatie_translatable::service_provider()));
    }

    fn register(&self, panel: Panel<U, P>, _config: &()) -> Panel<U, P> {
        panel.translation_driver(Driver {
            models: self.models.clone(),
            fallback: OnceLock::new(),
        })
    }
}

struct Driver {
    models: Vec<Arc<dyn Translates>>,
    // The search's, which reads no record and so no model's own: the package's, else the application's.
    fallback: OnceLock<Option<String>>,
}

impl Driver {
    fn of(&self, record: &ErasedRecord<'_>) -> laravel::Result<&dyn Translates> {
        self.models
            .iter()
            .find(|model| model.type_name() == record.type_name())
            .map(|model| &**model)
            .ok_or_else(|| {
                laravel::Error::msg(format!(
                    "the Translatable plugin translates no {}: name it with `Translatable::model`",
                    record.type_name()
                ))
            })
    }
}

impl TranslationDriver for Driver {
    fn is_translatable(&self, model: TypeId, column: &str) -> bool {
        self.models
            .iter()
            .any(|translated| translated.model() == model && translated.translates(column))
    }

    fn get_translation(
        &self,
        record: &ErasedRecord<'_>,
        column: &str,
        locale: &str,
        fallback: bool,
    ) -> laravel::Result<Option<Translation>> {
        self.of(record)?.get(record, column, locale, fallback, &settings())
    }

    fn set_translation<'a>(
        &'a self,
        record: &'a mut ErasedRecord<'static>,
        column: &'a str,
        locale: &'a str,
        value: Value,
    ) -> BoxFuture<'a, ()> {
        Box::pin(async move { self.of(record)?.set(record, column, locale, Some(value)).await })
    }

    fn forget_translation<'a>(
        &'a self,
        record: &'a mut ErasedRecord<'static>,
        column: &'a str,
        locale: &'a str,
    ) -> BoxFuture<'a, ()> {
        Box::pin(async move { self.of(record)?.set(record, column, locale, None).await })
    }

    fn fallback_locale(&self) -> Option<&str> {
        self.fallback
            .get_or_init(|| {
                let settings = settings();
                settings.fallback_locale.or(settings.app_fallback_locale)
            })
            .as_deref()
    }
}

// Spatie's settings as the application's configuration holds them, which its provider fills from the environment.
fn settings() -> Settings {
    Settings::from_config(&laravel::config())
}

// A model of the plugin's, through which the driver reaches a record's type.
trait Translates: Send + Sync {
    fn model(&self) -> TypeId;

    fn type_name(&self) -> &'static str;

    fn translates(&self, column: &str) -> bool;

    fn get(
        &self,
        record: &ErasedRecord<'_>,
        column: &str,
        locale: &str,
        fallback: bool,
        settings: &Settings,
    ) -> laravel::Result<Option<Translation>>;

    // Sets `locale`'s value, or with `None` removes it.
    fn set<'a>(
        &'a self,
        record: &'a mut ErasedRecord<'static>,
        column: &'a str,
        locale: &'a str,
        value: Option<Value>,
    ) -> BoxFuture<'a, ()>;
}

struct Of<M>(PhantomData<fn() -> M>);

impl<M: HasTranslations + Clone + Send + Sync + 'static> Translates for Of<M> {
    fn model(&self) -> TypeId {
        TypeId::of::<M>()
    }

    fn type_name(&self) -> &'static str {
        type_name::<M>()
    }

    fn translates(&self, column: &str) -> bool {
        M::TRANSLATABLE
            .iter()
            .chain(M::ADDITIONAL_TRANSLATABLE)
            .any(|translated| *translated == column)
    }

    fn get(
        &self,
        record: &ErasedRecord<'_>,
        column: &str,
        locale: &str,
        fallback: bool,
        settings: &Settings,
    ) -> laravel::Result<Option<Translation>> {
        // Spatie's view borrows the model mutably, even to read.
        let mut model = record.downcast_ref::<M>()?.clone();
        let fallback = fallback && model.use_fallback_locale();
        let model_fallback = model.get_fallback_locale().map(str::to_owned);
        let translations = model.translations(settings);
        let held = translations.get_translations(column, None)?;
        // Spatie reads the value without saying which locale gave it, so this follows its order: the locale asked
        // for, the model's fallback, else the package's, else the application's, then with `fallback_any` the first
        // that the record holds.
        let from = if held.contains_key(locale) {
            Some(locale.to_owned())
        } else if fallback {
            let configured = model_fallback
                .as_deref()
                .or(settings.fallback_locale.as_deref())
                .or(settings.app_fallback_locale.as_deref());
            match configured.filter(|configured| held.contains_key(*configured)) {
                Some(configured) => Some(configured.to_owned()),
                None if settings.fallback_any => held.keys().next().cloned(),
                None => None,
            }
        } else {
            None
        };
        let Some(from) = from else {
            return Ok(None);
        };
        Ok(Some(Translation {
            value: translations.get_translation(column, locale, fallback)?,
            locale: from,
        }))
    }

    fn set<'a>(
        &'a self,
        record: &'a mut ErasedRecord<'static>,
        column: &'a str,
        locale: &'a str,
        value: Option<Value>,
    ) -> BoxFuture<'a, ()> {
        Box::pin(async move {
            let settings = settings();
            let mut translations = record.downcast_mut::<M>()?.translations(&settings);
            match value {
                Some(value) => translations.set_translation(column, locale, value).await?,
                None => translations.forget_translation(column, locale).await?,
            };
            Ok(())
        })
    }
}

// Every Spatie package's provider is one type, `Package`, and Laravel registers a provider type once
// (spatie/laravel-package-tools-rust#17).
struct Spatie<P>(P);

impl<P: ServiceProvider> ServiceProvider for Spatie<P> {
    fn providers(&self, providers: &mut Providers) {
        self.0.providers(providers);
    }

    fn config(&self, config: &mut Config, env: &Env) {
        self.0.config(config, env);
    }

    fn register(&self, app: &mut Registrar) {
        self.0.register(app);
    }

    fn boot(&self, app: &Container) -> impl Future<Output = laravel::Result<()>> + Send {
        self.0.boot(app)
    }
}
