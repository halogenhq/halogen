//! The samples of docs/rust/infolists/color-entry.md.

pub mod usage {
    //#region infolists/color-entry/1
    use halogen::entries::{ColorEntry, Infolist};

    use crate::models::Product;

    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components((ColorEntry::new(Product::colors)
            .placeholder("One color only")
            .copyable()
            .wrap(),))
    }
    //#endregion infolists/color-entry/1
}
