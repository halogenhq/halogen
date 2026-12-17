//! The shop's own translation driver, which reads and writes a translatable column's JSON
//! map as it is, for a shop that installs no translations plugin.

//#region forms/translatable-fields/driver
use std::any::TypeId;

use halogen::form::{Translation, TranslationDriver};
use serde_json::{Map, Value};

use crate::models::Product;

/// Reads and writes the product's summary, falling back to English.
pub struct ShopTranslations;

impl TranslationDriver for ShopTranslations {
    fn is_translatable(&self, model: TypeId, column: &str) -> bool {
        model == TypeId::of::<Product>() && column == "summary"
    }

    fn get_translation(
        &self,
        translations: &Value,
        locale: &str,
        fallback: bool,
    ) -> Option<Translation> {
        let fallback = self.fallback_locale().filter(|_| fallback);
        [Some(locale), fallback]
            .into_iter()
            .flatten()
            .find_map(|locale| {
                let value = translations.get(locale).filter(|value| !value.is_null())?;
                Some(Translation {
                    value: value.clone(),
                    locale: locale.to_owned(),
                })
            })
    }

    fn set_translation(
        &self,
        translations: &mut Value,
        locale: &str,
        value: Value,
    ) -> laravel::Result<()> {
        match translations {
            Value::Object(map) => {
                map.insert(locale.to_owned(), value);
            }
            // A product without a summary yet holds `null`.
            other => *other = Value::Object(Map::from_iter([(locale.to_owned(), value)])),
        }
        Ok(())
    }

    fn forget_translation(
        &self,
        translations: &mut Value,
        locale: &str,
    ) -> laravel::Result<()> {
        if let Value::Object(map) = translations {
            map.remove(locale);
        }
        Ok(())
    }

    fn fallback_locale(&self) -> Option<&str> {
        Some("en")
    }
}
//#endregion forms/translatable-fields/driver
