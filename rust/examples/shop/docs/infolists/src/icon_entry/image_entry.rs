//! The samples of docs/infolists/image-entry.md.

pub mod disk {
    //#region infolists/icon-entry/image-entry-5
    use halogen::entries::{ImageEntry, Infolist};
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
            infolist.components((ImageEntry::new(Product::images)
                .alt("Photo of the product")
                .disk("public"),))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns((TextColumn::new(Product::name),))
        }
    }
    //#endregion infolists/icon-entry/image-entry-5
}

pub mod decorative {
    use crate::models::*;
    use halogen::entries::*;
    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components((
            //#region infolists/icon-entry/image-entry-4
            ImageEntry::new(Product::images)
                .decorative()
                .disk("public")
                .limit(1),
            //#endregion infolists/icon-entry/image-entry-4
        ))
    }
}

pub mod visibility {
    use crate::models::*;
    use halogen::entries::*;
    use halogen::form::FileVisibility;
    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components((
            //#region infolists/image-entry/visibility
            ImageEntry::new(Product::images)
                .alt("Photo of the product")
                .disk("s3")
                .visibility(FileVisibility::Public),
            //#endregion infolists/image-entry/visibility
        ))
    }
}

pub mod check_file_existence {
    use crate::models::*;
    use halogen::entries::*;
    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components((
            //#region infolists/icon-entry/image-entry-6
            ImageEntry::new(Product::images)
                .alt("Photo of the product")
                .disk("public")
                .check_file_existence(),
            //#endregion infolists/icon-entry/image-entry-6
        ))
    }
}

pub mod default_url {
    use crate::models::*;
    use halogen::entries::*;
    const NO_PHOTO_URL: &str = "data:image/svg+xml,<svg xmlns='http://www.w3.org/2000/svg' width='168' height='128'><rect width='168' height='128' fill='silver'/><path d='M14 104 62 46 92 78 112 58 154 104Z' fill='gray'/></svg>";
    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components((
            //#region infolists/icon-entry/image-entry-7
            ImageEntry::new(Product::images)
                .alt("Photo of the product")
                .disk("public")
                .default_url(NO_PHOTO_URL),
            //#endregion infolists/icon-entry/image-entry-7
        ))
    }
}

pub mod size {
    use crate::models::*;
    use halogen::entries::*;
    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components((
            //#region infolists/image-entry/size
            ImageEntry::new(Product::images)
                .alt("Photo of the product")
                .disk("public")
                .size(64),
            //#endregion infolists/image-entry/size
        ))
    }
}

pub mod image_width {
    use crate::models::*;
    use halogen::entries::*;
    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components((
            //#region infolists/image-entry/width
            ImageEntry::new(Product::images)
                .alt("Photo of the product")
                .disk("public")
                .size(64)
                .image_width(128),
            //#endregion infolists/image-entry/width
        ))
    }
}

pub mod square {
    use crate::models::*;
    use halogen::entries::*;
    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components((
            //#region infolists/image-entry/square
            ImageEntry::new(Product::images)
                .alt("Photo of the product")
                .disk("public")
                .size(96)
                .square(),
            //#endregion infolists/image-entry/square
        ))
    }
}

pub mod circular {
    use crate::models::*;
    use halogen::entries::*;
    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components((
            //#region infolists/image-entry/circular
            ImageEntry::new(Product::images)
                .alt("Photo of the product")
                .disk("public")
                .size(96)
                .circular(),
            //#endregion infolists/image-entry/circular
        ))
    }
}

pub mod usage {
    use crate::models::*;
    use halogen::entries::*;
    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components((
            //#region infolists/icon-entry/image-entry-1
            ImageEntry::new(Product::images)
                .alt("Photo of the product")
                .disk("public")
                .size(96)
                .stacked()
                .limit(2),
            //#endregion infolists/icon-entry/image-entry-1
        ))
    }
}

pub mod ring {
    use crate::models::*;
    use halogen::entries::*;
    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components((
            //#region infolists/icon-entry/image-entry-8
            ImageEntry::new(Product::images)
                .alt("Photo of the product")
                .disk("public")
                .circular()
                .stacked()
                .ring(3)
                .overlap(12),
            //#endregion infolists/icon-entry/image-entry-8
        ))
    }
}

pub mod wrap {
    use crate::models::*;
    use halogen::entries::*;
    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components((
            //#region infolists/image-entry/wrap
            ImageEntry::new(Product::images)
                .alt("Photo of the product")
                .disk("public")
                .wrap(),
            //#endregion infolists/image-entry/wrap
        ))
    }
}

pub mod openable {
    use crate::models::*;
    use halogen::entries::*;
    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components((
            //#region infolists/image-entry/openable
            ImageEntry::new(Product::images)
                .alt("Photo of the product")
                .disk("public")
                .openable(),
            //#endregion infolists/image-entry/openable
        ))
    }
}
