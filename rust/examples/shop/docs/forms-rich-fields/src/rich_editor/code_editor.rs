//! The samples of docs/forms/code-editor.md.

use halogen::form::*;

use crate::models::Product;

pub mod usage {
    //#region forms/rich-editor/code-editor-1
    use halogen::form::{CodeEditor, Form};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Product, ProductPolicy};

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components((CodeEditor::new(Product::structured_data),))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns((TextColumn::new(Product::name),))
        }
    }
    //#endregion forms/rich-editor/code-editor-1
}

pub fn language(form: Form<Product>) -> Form<Product> {
    form.components((
        //#region forms/rich-editor/code-editor-language
        CodeEditor::new(Product::structured_data).language(Language::Json),
        //#endregion forms/rich-editor/code-editor-language
    ))
}

pub fn default(form: Form<Product>) -> Form<Product> {
    form.components((
        //#region forms/rich-editor/code-editor-3
        CodeEditor::new(Product::structured_data)
            .language(Language::Json)
            .default(r#"{ "@context": "https://schema.org" }"#),
        //#endregion forms/rich-editor/code-editor-3
    ))
}
