//! The samples of docs/infolists/color-and-progress-entries.md.

pub mod usage {
    //#region infolists/icon-entry/color-entry-1
    use halogen::entries::{ColorEntry, Infolist};
    use halogen::form::{Form, TextInput};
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
            infolist.components((ColorEntry::new(Product::colors),))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns((TextColumn::new(Product::name),))
        }
    }
    //#endregion infolists/icon-entry/color-entry-1
}

pub mod copyable {
    use crate::models::*;
    use halogen::entries::*;
    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components((
            //#region infolists/color-and-progress-entries/copyable
            ColorEntry::new(Product::colors).copyable().wrap(),
            //#endregion infolists/color-and-progress-entries/copyable
        ))
    }
}
