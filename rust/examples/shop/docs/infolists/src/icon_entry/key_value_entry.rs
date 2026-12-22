//! The samples of docs/infolists/icon-entry.md.

pub mod usage {
    //#region infolists/icon-entry/key-value-entry-1
    use halogen::entries::{Infolist, KeyValueEntry};

    use crate::models::Product;

    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components((KeyValueEntry::new(Product::specifications)
            .key_label("Specification")
            .placeholder("No specifications")
            .column_span_full(),))
    }
    //#endregion infolists/icon-entry/key-value-entry-1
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
