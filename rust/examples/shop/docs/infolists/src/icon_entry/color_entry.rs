//! The samples of docs/infolists/color-entry.md.

pub mod usage {
    use crate::models::*;
    use halogen::entries::*;
    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components((
            //#region infolists/icon-entry/color-entry-1
            ColorEntry::new(Product::colors),
            //#endregion infolists/icon-entry/color-entry-1
        ))
    }
}

pub mod copyable {
    use crate::models::*;
    use halogen::entries::*;
    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components((
            //#region infolists/color-entry/copyable
            ColorEntry::new(Product::colors).copyable().wrap(),
            //#endregion infolists/color-entry/copyable
        ))
    }
}
