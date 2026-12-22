//! The samples of docs/infolists/code-and-key-value-entries.md.

pub mod usage {
    use crate::models::*;
    use halogen::entries::*;
    use halogen::form::Language;
    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components((
            //#region infolists/icon-entry/code-entry-1
            CodeEntry::new(Product::structured_data).language(Language::Json),
            //#endregion infolists/icon-entry/code-entry-1
        ))
    }
}

pub mod copyable {
    use crate::models::*;
    use halogen::entries::*;
    use halogen::form::Language;
    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components((
            //#region infolists/code-and-key-value-entries/copyable
            CodeEntry::new(Product::structured_data)
                .language(Language::Json)
                .copyable(),
            //#endregion infolists/code-and-key-value-entries/copyable
        ))
    }
}
