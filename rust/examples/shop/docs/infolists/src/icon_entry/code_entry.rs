//! The samples of docs/infolists/icon-entry.md.

pub mod usage {
    //#region infolists/icon-entry/code-entry-1
    use halogen::entries::{CodeEntry, Infolist};
    use halogen::form::Language;

    use crate::models::Product;

    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components((CodeEntry::new(Product::structured_data)
            .label("Structured data")
            .language(Language::Json)
            .copyable()
            .placeholder("None")
            .column_span_full(),))
    }
    //#endregion infolists/icon-entry/code-entry-1
}
