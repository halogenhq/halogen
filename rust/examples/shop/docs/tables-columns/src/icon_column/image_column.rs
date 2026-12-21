//! The samples of docs/tables/icon-column.md.

pub mod usage {
    //#region tables/icon-column/image-column-1
    use halogen::form::{Form, TextInput};
    use halogen::table::{ImageColumn, Table, TextColumn};

    use crate::models::{Product, ProductPolicy};

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components((TextInput::new(Product::name).required().max_length(255),))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns((
                ImageColumn::new(Product::images)
                    .label("Photos")
                    .alt("Product photo")
                    .disk("public")
                    .square()
                    .stacked()
                    .limit(3),
                TextColumn::new(Product::name).searchable(),
            ))
        }
    }
    //#endregion tables/icon-column/image-column-1
}

pub mod alt {
    use crate::models::Product;
    use halogen::table::{ImageColumn, Table};
    pub fn table(table: Table<Product>) -> Table<Product> {
        table.columns((
            //#region tables/icon-column/image-column-3
            ImageColumn::new(Product::images)
                .alt("Product photo")
                .disk("public"),
            //#endregion tables/icon-column/image-column-3
        ))
    }
}

pub mod decorative {
    use crate::models::Product;
    use halogen::table::{ImageColumn, Table};
    pub fn table(table: Table<Product>) -> Table<Product> {
        table.columns((
            //#region tables/icon-column/image-column-4
            ImageColumn::new(Product::images)
                .decorative()
                .disk("public")
                .limit(1),
            //#endregion tables/icon-column/image-column-4
        ))
    }
}

pub mod disk {
    use crate::models::Product;
    use halogen::table::{ImageColumn, Table};
    pub fn table(table: Table<Product>) -> Table<Product> {
        table.columns((
            //#region tables/icon-column/image-column-5
            ImageColumn::new(Product::images)
                .alt("Product photo")
                .disk("public"),
            //#endregion tables/icon-column/image-column-5
        ))
    }
}

pub mod visibility {
    use crate::models::Product;
    use halogen::form::FileVisibility;
    use halogen::table::{ImageColumn, Table};
    pub fn table(table: Table<Product>) -> Table<Product> {
        table.columns((
            //#region tables/icon-column/image-column-6
            ImageColumn::new(Product::images)
                .alt("Product photo")
                .disk("s3")
                .visibility(FileVisibility::Public),
            //#endregion tables/icon-column/image-column-6
        ))
    }
}

pub mod default_url {
    use crate::models::Product;
    use halogen::table::{ImageColumn, Table};
    pub fn table(table: Table<Product>) -> Table<Product> {
        table.columns((
            //#region tables/icon-column/image-column-7
            ImageColumn::new(Product::images)
                .alt("Product photo")
                .disk("public")
                .default_url("/images/no-photo.svg"),
            //#endregion tables/icon-column/image-column-7
        ))
    }
}

pub mod image_size {
    use crate::models::Product;
    use halogen::table::{ImageColumn, Table};
    pub fn table(table: Table<Product>) -> Table<Product> {
        table.columns((
            //#region tables/icon-column/image-column-8
            ImageColumn::new(Product::images)
                .decorative()
                .disk("public")
                .image_size(32)
                .limit(1),
            //#endregion tables/icon-column/image-column-8
        ))
    }
}

pub mod ring {
    use crate::models::Product;
    use halogen::table::{ImageColumn, Table};
    pub fn table(table: Table<Product>) -> Table<Product> {
        table.columns((
            //#region tables/icon-column/image-column-9
            ImageColumn::new(Product::images)
                .alt("Product photo")
                .disk("public")
                .circular()
                .stacked()
                .overlap(12)
                .ring(3),
            //#endregion tables/icon-column/image-column-9
        ))
    }
}
