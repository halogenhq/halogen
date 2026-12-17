// The samples of docs/rust/forms/translatable-fields.md, which no target compiles.

//#region forms/translatable-fields/model
#[laravel::model]
pub struct Product {
    pub id: i64,
    /// `{"en": "Linen apron", "vi": "Tạp dề vải lanh"}`
    pub name: Json<Value>,
    pub description: Option<Json<Value>>,
    pub price: Decimal,
    pub featured: bool,
}
//#endregion forms/translatable-fields/model

//#region forms/translatable-fields/panel
Panel::new(AdminPolicy::view_panel)
    .content_locale("en", Shop::English)
    .content_locale("vi", Shop::Vietnamese)
    .resource::<ProductResource>()
//#endregion forms/translatable-fields/panel

//#region forms/translatable-fields/fields
fn form(form: Form<Product>) -> Form<Product> {
    form.components((
        TextInput::new(Product::name)
            .translatable()
            .required()
            .max_length(120),
        MarkdownEditor::new(Product::description).translatable(),
        TextInput::new(Product::price).numeric().required(),
    ))
}
//#endregion forms/translatable-fields/fields

//#region forms/translatable-fields/required-locales
TextInput::new(Product::name)
    .translatable()
    .required_locales(["en", "vi"])
//#endregion forms/translatable-fields/required-locales

//#region forms/translatable-fields/expression
Toggle::new(Product::featured).visible_when(field(Product::name).filled())
//#endregion forms/translatable-fields/expression

//#region forms/translatable-fields/driver
use halogen::form::{Translation, TranslationDriver};

/// Reads and writes the translations of the columns that `columns` lists.
struct JsonTranslations {
    columns: Vec<(TypeId, &'static str)>,
}

impl TranslationDriver for JsonTranslations {
    fn is_translatable(&self, model: TypeId, column: &str) -> bool {
        self.columns.contains(&(model, column))
    }

    fn get_translation(&self, translations: &Value, locale: &str, fallback: bool) -> Option<Translation> {
        let value = translations.get(locale).filter(|value| !value.is_null())?;
        Some(Translation { value: value.clone(), locale: locale.to_owned() })
    }

    fn set_translation(&self, translations: &mut Value, locale: &str, value: Value) -> laravel::Result<()> {
        if let Value::Object(map) = translations {
            map.insert(locale.to_owned(), value);
        }
        Ok(())
    }

    fn forget_translation(&self, translations: &mut Value, locale: &str) -> laravel::Result<()> {
        if let Value::Object(map) = translations {
            map.remove(locale);
        }
        Ok(())
    }
}
//#endregion forms/translatable-fields/driver

//#region forms/translatable-fields/test
/// The shop's panel, with a driver over the JSON maps themselves in place of the plugin's.
fn with_translations() -> ApplicationBuilder {
    app::testing::create_with(
        app::admin::panel()
            .translation_driver(FakeTranslations::new().translates(Product::name).fallback("en")),
    )
}
//#endregion forms/translatable-fields/test
