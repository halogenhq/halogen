//! The samples of docs/infolists/code-and-key-value-entries.md.

pub mod usage {
    use crate::models::*;
    use halogen::entries::*;
    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components((
            //#region infolists/icon-entry/key-value-entry-1
            KeyValueEntry::new(Product::specifications),
            //#endregion infolists/icon-entry/key-value-entry-1
        ))
    }
}

pub mod value_label {
    use crate::models::*;
    use halogen::entries::*;
    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components((
            //#region infolists/icon-entry/key-value-entry-4
            KeyValueEntry::new(Product::specifications)
                .key_label("Specification")
                .value_label("Detail"),
            //#endregion infolists/icon-entry/key-value-entry-4
        ))
    }
}
