//! The samples of docs/infolists/file-entry.md.

pub mod manual {
    use crate::models::*;
    use halogen::entries::*;
    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components([
            //#region infolists/file-entry/manual
            FileEntry::new(Product::manual).disk("public"),
            //#endregion infolists/file-entry/manual
        ])
    }
}

pub mod list {
    use crate::models::*;
    use halogen::entries::*;
    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components([
            //#region infolists/file-entry/list
            FileEntry::new(Product::images).disk("public"),
            //#endregion infolists/file-entry/list
        ])
    }
}

pub mod file_names {
    use crate::models::*;
    use halogen::entries::*;
    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components([
            //#region infolists/file-entry/file-names
            FileEntry::new(Product::manual)
                .disk("public")
                .file_names(Product::manual_name),
            //#endregion infolists/file-entry/file-names
        ])
    }
}

pub mod visibility {
    use crate::models::*;
    use halogen::entries::*;
    use halogen::form::FileVisibility;
    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components([
            //#region infolists/file-entry/visibility
            FileEntry::new(Product::manual)
                .disk("s3")
                .visibility(FileVisibility::Public),
            //#endregion infolists/file-entry/visibility
        ])
    }
}
