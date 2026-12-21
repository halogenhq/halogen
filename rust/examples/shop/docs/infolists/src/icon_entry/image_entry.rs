//! The samples of docs/infolists/icon-entry.md.

pub mod usage {
    //#region infolists/icon-entry/image-entry-1
    use halogen::entries::{ImageEntry, Infolist};

    use crate::models::Product;

    fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components((ImageEntry::new(Product::images)
            .alt("Photo of the product")
            .disk("public")
            .stacked()
            .limit(4)
            .size(96)
            .placeholder("No photos")
            .column_span_full(),))
    }
    //#endregion infolists/icon-entry/image-entry-1
}

pub mod decorative {
    use crate::models::*;
    use halogen::entries::*;
    fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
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

pub mod disk {
    use crate::models::*;
    use halogen::entries::*;
    fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components((
            //#region infolists/icon-entry/image-entry-5
            ImageEntry::new(Product::images)
                .alt("Photo of the product")
                .disk("public"),
            //#endregion infolists/icon-entry/image-entry-5
        ))
    }
}

pub mod check_file_existence {
    use crate::models::*;
    use halogen::entries::*;
    fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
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
    fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components((
            //#region infolists/icon-entry/image-entry-7
            ImageEntry::new(Product::images)
                .alt("Photo of the product")
                .disk("public")
                .default_url("/images/no-photo.svg"),
            //#endregion infolists/icon-entry/image-entry-7
        ))
    }
}

pub mod ring {
    use crate::models::*;
    use halogen::entries::*;
    fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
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
