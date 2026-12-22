//! The samples of docs/infolists/color-and-progress-entries.md.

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
            //#region infolists/color-and-progress-entries/copyable
            ColorEntry::new(Product::colors).copyable().wrap(),
            //#endregion infolists/color-and-progress-entries/copyable
        ))
    }
}
