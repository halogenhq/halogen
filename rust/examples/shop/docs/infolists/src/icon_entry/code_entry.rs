//! The samples of docs/infolists/code-and-key-value-entries.md.

pub mod usage {
    //#region infolists/icon-entry/code-entry-1
    use halogen::entries::{CodeEntry, Infolist};
    use halogen::form::{Form, Language, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Product, ProductPolicy};

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components((TextInput::new(Product::name).required(),))
        }

        fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
            infolist.components((
                CodeEntry::new(Product::structured_data).language(Language::Json),
            ))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns((TextColumn::new(Product::name),))
        }
    }
    //#endregion infolists/icon-entry/code-entry-1
}

pub mod copyable {
    use crate::models::*;
    use halogen::entries::*;
    use halogen::form::Language;
    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components((
            //#region infolists/code-and-key-value-entries/copyable
            CodeEntry::new(Product::structured_data)
                .language(Language::Json)
                .copyable(),
            //#endregion infolists/code-and-key-value-entries/copyable
        ))
    }
}
