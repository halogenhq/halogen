//! The samples of docs/infolists/icon-entry.md.

pub mod usage {
    //#region infolists/icon-entry/color-entry-1
    use halogen::entries::{ColorEntry, Infolist};

    use crate::models::Product;

    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components((ColorEntry::new(Product::colors)
            .placeholder("One color only")
            .copyable()
            .wrap(),))
    }
    //#endregion infolists/icon-entry/color-entry-1
}
