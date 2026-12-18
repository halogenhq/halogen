//! The shop's own translation driver, which reads and writes a translatable column's JSON
//! map as it is, for a shop that installs no translations plugin.

//#region forms/translatable-fields/driver
use std::any::TypeId;

use halogen::ErasedRecord;
use halogen::custom::BoxFuture;
use halogen::form::{Translation, TranslationDriver};
use laravel::db::Json;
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
        record: &ErasedRecord<'_>,
        _column: &str,
        locale: &str,
        fallback: bool,
    ) -> laravel::Result<Option<Translation>> {
        let summary = summary(record.downcast_ref::<Product>()?);
        let fallback = self.fallback_locale().filter(|_| fallback);
        Ok([Some(locale), fallback]
            .into_iter()
            .flatten()
            .find_map(|locale| {
                let value = summary.get(locale).filter(|value| !value.is_null())?;
                Some(Translation {
                    value: value.clone(),
                    locale: locale.to_owned(),
                })
            }))
    }

    fn set_translation<'a>(
        &'a self,
        record: &'a mut ErasedRecord<'static>,
        _column: &'a str,
        locale: &'a str,
        value: Value,
    ) -> BoxFuture<'a, ()> {
        Box::pin(async move {
            let product = record.downcast_mut::<Product>()?;
            let mut summary = summary(product);
            summary.insert(locale.to_owned(), value);
            product.summary = Some(Json(Value::Object(summary)));
            Ok(())
        })
    }

    fn forget_translation<'a>(
        &'a self,
        record: &'a mut ErasedRecord<'static>,
        _column: &'a str,
        locale: &'a str,
    ) -> BoxFuture<'a, ()> {
        Box::pin(async move {
            let product = record.downcast_mut::<Product>()?;
            let mut summary = summary(product);
            summary.remove(locale);
            product.summary = Some(Json(Value::Object(summary)));
            Ok(())
        })
    }

    fn fallback_locale(&self) -> Option<&str> {
        Some("en")
    }
}

// A product without a summary yet holds `None`.
fn summary(product: &Product) -> Map<String, Value> {
    match &product.summary {
        Some(Json(Value::Object(summary))) => summary.clone(),
        _ => Map::new(),
    }
}
//#endregion forms/translatable-fields/driver
