use std::any::{TypeId, type_name};

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

use crate::form::{Translation, TranslationDriver};
use crate::model_column::ModelColumn;
use crate::resource::{BoxFuture, ErasedRecord};

/// A [`TranslationDriver`] over the records' JSON maps themselves, for the tests of a panel with
/// translatable fields where no translations plugin is installed: a value is the one that the
/// record's map holds in the locale, or with the fallback in the [`fallback`](Self::fallback)
/// locale. It runs no mutator, accessor or event, and reads and writes a record through its JSON, so
/// its model derives `Deserialize` beside `Serialize`.
///
/// ```ignore
/// Panel::new(AdminPolicy::view_panel)
///     .content_locale("en", "English")
///     .content_locale("vi", "Vietnamese")
///     .translation_driver(FakeTranslations::new().translates(Meetup::title))
/// ```
#[derive(Debug, Clone, Default)]
pub struct FakeTranslations {
    columns: Vec<Translated>,
    fallback: Option<String>,
}

#[derive(Debug, Clone)]
struct Translated {
    model: TypeId,
    type_name: &'static str,
    column: &'static str,
    read: fn(&ErasedRecord<'_>, &str) -> laravel::Result<Map<String, Value>>,
    write: fn(&mut ErasedRecord<'static>, &str, Map<String, Value>) -> laravel::Result<()>,
}

impl FakeTranslations {
    /// A driver that translates no column yet.
    pub fn new() -> Self {
        Self::default()
    }

    /// Translates `column`, such as `Meetup::title`.
    pub fn translates<M, C>(mut self, column: C) -> Self
    where
        M: Serialize + DeserializeOwned + Send + Sync + 'static,
        C: ModelColumn<M>,
    {
        self.columns.push(Translated {
            model: TypeId::of::<M>(),
            type_name: type_name::<M>(),
            column: column.name(),
            read: read::<M>,
            write: write::<M>,
        });
        self
    }

    /// Falls back to `locale`'s value when a record holds none in the locale asked for.
    pub fn fallback(mut self, locale: impl Into<String>) -> Self {
        self.fallback = Some(locale.into());
        self
    }

    fn translated(&self, record: &ErasedRecord<'_>, column: &str) -> laravel::Result<&Translated> {
        self.columns
            .iter()
            .find(|translated| translated.type_name == record.type_name() && translated.column == column)
            .ok_or_else(|| laravel::Error::msg(format!("FakeTranslations doesn't translate {column}")))
    }

    async fn change(
        &self,
        record: &mut ErasedRecord<'static>,
        column: &str,
        change: impl FnOnce(&mut Map<String, Value>),
    ) -> laravel::Result<()> {
        let translated = self.translated(record, column)?;
        let mut translations = (translated.read)(record, column)?;
        change(&mut translations);
        (translated.write)(record, column, translations)
    }
}

impl TranslationDriver for FakeTranslations {
    fn is_translatable(&self, model: TypeId, column: &str) -> bool {
        self.columns
            .iter()
            .any(|translated| translated.model == model && translated.column == column)
    }

    fn get_translation(
        &self,
        record: &ErasedRecord<'_>,
        column: &str,
        locale: &str,
        fallback: bool,
    ) -> laravel::Result<Option<Translation>> {
        let translations = (self.translated(record, column)?.read)(record, column)?;
        let fallback = self.fallback.as_deref().filter(|_| fallback);
        Ok([Some(locale), fallback].into_iter().flatten().find_map(|locale| {
            let value = translations.get(locale).filter(|value| !value.is_null())?;
            Some(Translation {
                value: value.clone(),
                locale: locale.to_owned(),
            })
        }))
    }

    fn set_translation<'a>(
        &'a self,
        record: &'a mut ErasedRecord<'static>,
        column: &'a str,
        locale: &'a str,
        value: Value,
    ) -> BoxFuture<'a, ()> {
        Box::pin(self.change(record, column, move |translations| {
            translations.insert(locale.to_owned(), value);
        }))
    }

    fn forget_translation<'a>(
        &'a self,
        record: &'a mut ErasedRecord<'static>,
        column: &'a str,
        locale: &'a str,
    ) -> BoxFuture<'a, ()> {
        Box::pin(self.change(record, column, move |translations| {
            translations.remove(locale);
        }))
    }

    fn fallback_locale(&self) -> Option<&str> {
        self.fallback.as_deref()
    }
}

fn read<M: Serialize + 'static>(record: &ErasedRecord<'_>, column: &str) -> laravel::Result<Map<String, Value>> {
    match serde_json::to_value(record.downcast_ref::<M>()?)?
        .get_mut(column)
        .map(Value::take)
    {
        Some(Value::Object(translations)) => Ok(translations),
        Some(Value::Null) | None => Ok(Map::new()),
        Some(_) => Err(laravel::Error::msg(format!("{column} holds no map of locales"))),
    }
}

fn write<M: Serialize + DeserializeOwned + 'static>(
    record: &mut ErasedRecord<'static>,
    column: &str,
    translations: Map<String, Value>,
) -> laravel::Result<()> {
    let model = record.downcast_mut::<M>()?;
    let mut json = serde_json::to_value(&*model)?;
    if let Value::Object(attributes) = &mut json {
        attributes.insert(column.to_owned(), Value::Object(translations));
    }
    *model = serde_json::from_value(json)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::pin::pin;
    use std::task::{Context, Poll, Waker};

    use serde::Deserialize;
    use serde_json::json;

    use super::*;
    use crate::model_column::fixtures::Post;

    #[derive(Serialize, Deserialize)]
    struct Meetup {
        title: Option<Value>,
    }

    struct Title;

    impl ModelColumn<Meetup> for Title {
        type Value = Option<Value>;

        fn name(&self) -> &'static str {
            "title"
        }
    }

    fn ready<F: Future>(future: F) -> F::Output {
        match pin!(future).as_mut().poll(&mut Context::from_waker(Waker::noop())) {
            Poll::Ready(output) => output,
            Poll::Pending => panic!("the future waited"),
        }
    }

    #[test]
    fn reads_a_locale_or_its_fallback_and_says_which() {
        let driver = FakeTranslations::new().translates(Title).fallback("en");
        let meetup = Meetup {
            title: Some(json!({ "en": "Hello", "vi": null })),
        };
        let record = ErasedRecord::new("meetups", &meetup);
        assert!(driver.is_translatable(TypeId::of::<Meetup>(), "title"));
        assert!(!driver.is_translatable(TypeId::of::<Post>(), "title"));
        assert_eq!(driver.fallback_locale(), Some("en"));
        assert_eq!(driver.get_translation(&record, "title", "vi", false).unwrap(), None);
        assert_eq!(
            driver.get_translation(&record, "title", "vi", true).unwrap(),
            Some(Translation {
                value: json!("Hello"),
                locale: "en".into()
            })
        );
    }

    #[test]
    fn writes_and_forgets_a_locale() {
        let driver = FakeTranslations::new().translates(Title);
        let mut record = ErasedRecord::owned("meetups", Meetup { title: None });
        ready(driver.set_translation(&mut record, "title", "vi", json!("Xin chào"))).unwrap();
        ready(driver.set_translation(&mut record, "title", "en", json!("Hello"))).unwrap();
        ready(driver.forget_translation(&mut record, "title", "vi")).unwrap();
        assert_eq!(
            record.downcast_ref::<Meetup>().unwrap().title,
            Some(json!({ "en": "Hello" }))
        );
    }
}
