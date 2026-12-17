use std::any::TypeId;

use serde_json::{Map, Value};

use crate::form::{Translation, TranslationDriver};
use crate::model_column::ModelColumn;

/// A [`TranslationDriver`] over the JSON maps themselves, for the tests of a panel with
/// translatable fields where no translations plugin is installed: a value is the one that its map
/// holds in the locale, or with the fallback in the [`fallback`](Self::fallback) locale.
///
/// ```ignore
/// Panel::new(AdminPolicy::view_panel)
///     .content_locale("en", "English")
///     .content_locale("vi", "Vietnamese")
///     .translation_driver(FakeTranslations::new().translates(Meetup::title))
/// ```
#[derive(Debug, Clone, Default)]
pub struct FakeTranslations {
    columns: Vec<(TypeId, &'static str)>,
    fallback: Option<String>,
}

impl FakeTranslations {
    /// A driver that translates no column yet.
    pub fn new() -> Self {
        Self::default()
    }

    /// Translates `column`, such as `Meetup::title`.
    pub fn translates<M: 'static, C: ModelColumn<M>>(mut self, column: C) -> Self {
        self.columns.push((TypeId::of::<M>(), column.name()));
        self
    }

    /// Falls back to `locale`'s value when a map holds none in the locale asked for.
    pub fn fallback(mut self, locale: impl Into<String>) -> Self {
        self.fallback = Some(locale.into());
        self
    }
}

impl TranslationDriver for FakeTranslations {
    fn is_translatable(&self, model: TypeId, column: &str) -> bool {
        self.columns.contains(&(model, column))
    }

    fn get_translation(&self, translations: &Value, locale: &str, fallback: bool) -> Option<Translation> {
        let fallback = self.fallback.as_deref().filter(|_| fallback);
        [Some(locale), fallback].into_iter().flatten().find_map(|locale| {
            let value = translations.get(locale).filter(|value| !value.is_null())?;
            Some(Translation {
                value: value.clone(),
                locale: locale.to_owned(),
            })
        })
    }

    fn set_translation(&self, translations: &mut Value, locale: &str, value: Value) -> laravel::Result<()> {
        object(translations).insert(locale.to_owned(), value);
        Ok(())
    }

    fn forget_translation(&self, translations: &mut Value, locale: &str) -> laravel::Result<()> {
        object(translations).remove(locale);
        Ok(())
    }

    fn fallback_locale(&self) -> Option<&str> {
        self.fallback.as_deref()
    }
}

fn object(value: &mut Value) -> &mut Map<String, Value> {
    if !value.is_object() {
        *value = Value::Object(Map::new());
    }
    match value {
        Value::Object(map) => map,
        _ => unreachable!("the value was just made an object"),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::model_column::fixtures::Post;

    #[test]
    fn reads_a_locale_or_its_fallback_and_says_which() {
        let driver = FakeTranslations::new().translates(Post::HEADLINE).fallback("en");
        let headline = json!({ "en": "Hello", "vi": null });
        assert!(driver.is_translatable(TypeId::of::<Post>(), "headline"));
        assert!(!driver.is_translatable(TypeId::of::<Post>(), "title"));
        assert_eq!(driver.fallback_locale(), Some("en"));
        assert_eq!(driver.get_translation(&headline, "vi", false), None);
        assert_eq!(
            driver.get_translation(&headline, "vi", true),
            Some(Translation {
                value: json!("Hello"),
                locale: "en".into()
            })
        );
    }

    #[test]
    fn writes_and_forgets_a_locale() {
        let driver = FakeTranslations::new();
        let mut headline = Value::Null;
        driver.set_translation(&mut headline, "vi", json!("Xin chào")).unwrap();
        driver.set_translation(&mut headline, "en", json!("Hello")).unwrap();
        driver.forget_translation(&mut headline, "vi").unwrap();
        assert_eq!(headline, json!({ "en": "Hello" }));
    }
}
