//! The samples of docs/infolists/file-entry.md.

pub mod manual {
    //#region infolists/file-entry/manual
    use halogen::entries::{FileEntry, Infolist};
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
            infolist.components((FileEntry::new(Product::manual).disk("public"),))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns((TextColumn::new(Product::name),))
        }
    }
    //#endregion infolists/file-entry/manual
}

pub mod list {
    use crate::models::*;
    use halogen::entries::*;
    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components((
            //#region infolists/file-entry/list
            FileEntry::new(Product::images).disk("public"),
            //#endregion infolists/file-entry/list
        ))
    }
}

pub mod file_names {
    use crate::models::*;
    use halogen::entries::*;
    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components((
            //#region infolists/file-entry/file-names
            FileEntry::new(Product::manual)
                .disk("public")
                .file_names(Product::manual_name),
            //#endregion infolists/file-entry/file-names
        ))
    }
}

pub mod visibility {
    use crate::models::*;
    use halogen::entries::*;
    use halogen::form::FileVisibility;
    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components((
            //#region infolists/file-entry/visibility
            FileEntry::new(Product::manual)
                .disk("s3")
                .visibility(FileVisibility::Public),
            //#endregion infolists/file-entry/visibility
        ))
    }
}
