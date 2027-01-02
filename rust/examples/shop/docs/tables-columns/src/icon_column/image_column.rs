//! The samples of docs/tables/image-column.md.

pub mod usage {
    use halogen::form::{Form, TextInput};
    use halogen::table::{ImageColumn, Table};

    use crate::models::{Product, ProductPolicy};

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components([TextInput::new(Product::name).required().max_length(255)])
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns([
                //#region tables/icon-column/image-column-1
                ImageColumn::new(Product::images)
                    .label("Photos")
                    .alt("Product photo")
                    .disk("public")
                    .square()
                    .stacked()
                    .limit(2),
                //#endregion tables/icon-column/image-column-1
            ])
        }
    }
}

pub mod alt {
    //#region tables/icon-column/image-column-3
    use halogen::form::{Form, TextInput};
    use halogen::table::{ImageColumn, Table};

    use crate::models::{Product, ProductPolicy};

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components([TextInput::new(Product::name).required()])
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns([ImageColumn::new(Product::images)
                .alt("Product photo")
                .disk("public")])
        }
    }
    //#endregion tables/icon-column/image-column-3
}

pub mod decorative {
    use crate::models::Product;
    use halogen::table::{ImageColumn, Table};
    pub fn table(table: Table<Product>) -> Table<Product> {
        table.columns([
            //#region tables/icon-column/image-column-4
            ImageColumn::new(Product::images)
                .decorative()
                .disk("public")
                .limit(1),
            //#endregion tables/icon-column/image-column-4
        ])
    }
}

pub mod visibility {
    use crate::models::Product;
    use halogen::form::FileVisibility;
    use halogen::table::{ImageColumn, Table};
    pub fn table(table: Table<Product>) -> Table<Product> {
        table.columns([
            //#region tables/icon-column/image-column-6
            ImageColumn::new(Product::images)
                .alt("Product photo")
                .disk("s3")
                .visibility(FileVisibility::Public),
            //#endregion tables/icon-column/image-column-6
        ])
    }
}

pub mod default_url {
    use crate::models::Product;
    use halogen::table::{ImageColumn, Table};
    const PLACEHOLDER_URL: &str = "data:image/svg+xml,<svg xmlns='http://www.w3.org/2000/svg' width='48' height='40'><rect width='48' height='40' fill='silver'/><path d='M4 32 18 14 26 24 32 18 44 32Z' fill='gray'/></svg>";

    pub fn table(table: Table<Product>) -> Table<Product> {
        table.columns([
            //#region tables/icon-column/image-column-7
            ImageColumn::new(Product::images)
                .alt("Product photo")
                .disk("public")
                .default_url(PLACEHOLDER_URL),
            //#endregion tables/icon-column/image-column-7
        ])
    }
}

pub mod image_size {
    use crate::models::Product;
    use halogen::table::{ImageColumn, Table};
    pub fn table(table: Table<Product>) -> Table<Product> {
        table.columns([
            //#region tables/icon-column/image-column-8
            ImageColumn::new(Product::images)
                .alt("Product photo")
                .disk("public")
                .image_size(32)
                .limit(1),
            //#endregion tables/icon-column/image-column-8
        ])
    }
}

pub mod ring {
    use crate::models::Product;
    use halogen::table::{ImageColumn, Table};
    pub fn table(table: Table<Product>) -> Table<Product> {
        table.columns([
            //#region tables/icon-column/image-column-9
            ImageColumn::new(Product::images)
                .alt("Product photo")
                .disk("public")
                .circular()
                .stacked()
                .overlap(12)
                .ring(3),
            //#endregion tables/icon-column/image-column-9
        ])
    }
}

pub mod dimensions {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Product>) -> Table<Product> {
        table.columns([
            //#region tables/image-column/dimensions
            ImageColumn::new(Product::images)
                .alt("Product photo")
                .disk("public")
                .image_height(48)
                .image_width(72),
            //#endregion tables/image-column/dimensions
        ])
    }
}

pub mod wrap {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Product>) -> Table<Product> {
        table.columns((
            TextColumn::new(Product::name),
            //#region tables/image-column/wrap
            ImageColumn::new(Product::images)
                .alt("Product photo")
                .disk("public")
                .square()
                .width("8rem")
                .wrap(),
            //#endregion tables/image-column/wrap
        ))
    }
}

pub mod card {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Product>) -> Table<Product> {
        table.columns((
            //#region tables/image-column/card
            ImageColumn::new(Product::images)
                .alt("Product photo")
                .disk("public")
                .card_image(),
            TextColumn::new(Product::name).card_title(),
            //#endregion tables/image-column/card
        ))
    }
}

pub mod openable {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Product>) -> Table<Product> {
        table.columns([
            //#region tables/image-column/openable
            ImageColumn::new(Product::images)
                .alt("Product photo")
                .disk("public")
                .openable(),
            //#endregion tables/image-column/openable
        ])
    }
}

pub mod url_with {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Product>) -> Table<Product> {
        table.columns([
            //#region tables/image-column/url
            ImageColumn::new(Product::images)
                .alt("Product photo")
                .disk("public")
                .url_with(|product: &Product| {
                    Some(format!("https://shop.example/products/{}", product.slug))
                })
                .open_url_in_new_tab(),
            //#endregion tables/image-column/url
        ])
    }
}

pub mod related {
    //#region tables/image-column/related
    use std::collections::HashMap;

    use halogen::NamedImage;
    use halogen::form::{Change, Read, RelatedValue, Save};
    use halogen::table::{ImageColumn, Table, TextColumn};
    use laravel::http::client;

    use crate::models::Product;

    pub fn table(table: Table<Product>) -> Table<Product> {
        table.columns((
            TextColumn::new(Product::name),
            ImageColumn::related("studio_photos", StudioPhotos)
                .square()
                .limit(3),
        ))
    }

    /// The photos that the studio keeps of each product.
    pub struct StudioPhotos;

    impl RelatedValue<Product> for StudioPhotos {
        type Value = Vec<NamedImage>;

        async fn load(
            &self,
            products: &[&Product],
            _read: &Read,
        ) -> laravel::Result<Vec<Vec<NamedImage>>> {
            let slugs: Vec<&str> = products
                .iter()
                .map(|product| product.slug.as_str())
                .collect();
            let mut photos: HashMap<String, Vec<NamedImage>> =
                client::post("https://api.studio.example/photos")
                    .json(slugs)
                    .ensure_successful()
                    .await?
                    .json()?;
            Ok(products
                .iter()
                .map(|product| photos.remove(&product.slug).unwrap_or_default())
                .collect())
        }

        // The studio changes the photos itself.
        async fn save(
            &self,
            _product: &Product,
            _photos: Vec<NamedImage>,
            _save: &Save<'_>,
        ) -> laravel::Result<Option<Change>> {
            Ok(None)
        }
    }
    //#endregion tables/image-column/related
}
