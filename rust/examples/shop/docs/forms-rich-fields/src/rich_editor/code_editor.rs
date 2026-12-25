//! The samples of docs/forms/code-editor.md.

use halogen::form::*;

use crate::models::Product;

pub fn usage(form: Form<Product>) -> Form<Product> {
    form.components([
        //#region forms/rich-editor/code-editor-1
        CodeEditor::new(Product::structured_data),
        //#endregion forms/rich-editor/code-editor-1
    ])
}

pub fn language(form: Form<Product>) -> Form<Product> {
    form.components([
        //#region forms/rich-editor/code-editor-language
        CodeEditor::new(Product::structured_data).language(Language::Json),
        //#endregion forms/rich-editor/code-editor-language
    ])
}

pub fn default(form: Form<Product>) -> Form<Product> {
    form.components([
        //#region forms/rich-editor/code-editor-3
        CodeEditor::new(Product::structured_data)
            .language(Language::Json)
            .default(r#"{ "@context": "https://schema.org" }"#),
        //#endregion forms/rich-editor/code-editor-3
    ])
}
