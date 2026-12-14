//! The samples of docs/rust/infolists/key-value-entry.md.

pub mod usage {
    //#region infolists/key-value-entry/1
    use halogen::entries::{Infolist, KeyValueEntry};

    use crate::models::Product;

    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components((KeyValueEntry::new(Product::specifications)
            .key_label("Specification")
            .placeholder("No specifications")
            .column_span_full(),))
    }
    //#endregion infolists/key-value-entry/1
}

pub mod value_label {
    use crate::models::*;
    use halogen::entries::*;
    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components((
            //#region infolists/key-value-entry/4
            KeyValueEntry::new(Product::specifications)
                .key_label("Specification")
                .value_label("Detail"),
            //#endregion infolists/key-value-entry/4
        ))
    }
}
