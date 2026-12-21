//! The samples of docs/forms/rich-editor.md.

pub mod usage {
    //#region forms/rich-editor/code-editor-1
    use halogen::form::{CodeEditor, Form, Language, Select, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Category, Product, ProductPolicy};

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components((
                TextInput::new(Product::name).required().max_length(255),
                TextInput::new(Product::slug).required().unique(),
                TextInput::new(Product::sku)
                    .required()
                    .max_length(32)
                    .unique(),
                TextInput::new(Product::price)
                    .prefix("$")
                    .required()
                    .min_value(0.0),
                Select::relationship(Product::category_id, Category::name).required(),
                CodeEditor::new(Product::structured_data)
                    .label("Structured data")
                    .language(Language::Json)
                    .helper_text("JSON-LD that the product page adds to its own.")
                    .column_span_full(),
            ))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns((TextColumn::new(Product::name).searchable(),))
        }
    }
    //#endregion forms/rich-editor/code-editor-1

    pub fn form(form: halogen::form::Form<Product>) -> halogen::form::Form<Product> {
        <ProductResource as halogen::ResourceHooks>::form(form)
    }
}

pub mod default {
    //#region forms/rich-editor/code-editor-3
    use halogen::form::*;

    use crate::models::Product;

    fn form(form: Form<Product>) -> Form<Product> {
        form.components((CodeEditor::new(Product::structured_data)
            .language(Language::Json)
            .default(r#"{ "@context": "https://schema.org" }"#),))
    }
    //#endregion forms/rich-editor/code-editor-3
}
