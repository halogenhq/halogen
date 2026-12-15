//! The test samples of docs/rust/resources/record-stores.md.

mod register_resource {
    //#region resources/record-stores/2
    use halogen::Icon;
    use halogen::form::{Form, TextInput};
    use halogen::table::{SortDirection, Table, TextColumn};
    use laravel::auth::{Access, policy};

    use crate::admin::Department;
    use crate::models::{Product, User};
    use crate::stores::{ProductPhoto, ProductPhotos};

    /// The photos that the product form uploads, which arrive and change through that
    /// form.
    #[halogen::resource(
        store = ProductPhotos,
        policy = ProductPhotoPolicy,
        slug = "photos",
        model_label = "photo",
        navigation_icon = Icon::Images,
        navigation_group = Department::Catalog,
        navigation_sort = 3,
        record_title_attribute = ProductPhoto::name,
        without_create_page,
        without_edit_page,
        without_view_page
    )]
    impl halogen::StoreHooks for ProductPhotoResource {
        fn form(form: Form<ProductPhoto>) -> Form<ProductPhoto> {
            form.components((TextInput::new(ProductPhoto::name).required(),))
        }

        fn table(table: Table<ProductPhoto>) -> Table<ProductPhoto> {
            table
                .columns((
                    TextColumn::new(ProductPhoto::name)
                        .label("File name")
                        .sortable()
                        .searchable(),
                    TextColumn::new(ProductPhoto::size)
                        .numeric(0)
                        .suffix(" bytes")
                        .sortable(),
                ))
                .default_sort(ProductPhoto::size, SortDirection::Desc)
                .paginated([25, 50])
        }
    }

    /// The whole team browses the photos, and an admin deletes those that no product
    /// shows.
    pub struct ProductPhotoPolicy;

    #[policy]
    impl ProductPhotoPolicy {
        pub fn view_any(_user: &User) -> bool {
            true
        }

        pub fn create(_user: &User) -> Access {
            Access::deny("Add a photo from its product's form.")
        }

        pub fn update(_user: &User, _photo: &ProductPhoto) -> Access {
            Access::deny("Change a photo from its product's form.")
        }

        pub async fn delete(
            user: &User,
            photo: &ProductPhoto,
        ) -> laravel::Result<Access> {
            if !user.is_admin() {
                return Ok(Access::deny("Only an admin deletes a photo."));
            }
            let path = format!("products/{}", photo.name);
            let shown = Product::query()
                .filter(Product::images.json_contains(path.as_str()))
                .exists()
                .await?;
            Ok(match shown {
                true => Access::deny(
                    "A product shows this photo: remove it from the product first.",
                ),
                false => Access::allow(),
            })
        }
    }
    //#endregion resources/record-stores/2
}

mod check_store_contract {
    //#region resources/record-stores/4
    use app::models::User;
    use halogen::testing::prelude::*;
    use halogen::testing::{StoreFixtures, assert_store_conforms};
    use laravel::storage;
    use laravel::testing::prelude::*;

    use crate::stores::{ProductPhoto, ProductPhotos};

    #[laravel::test]
    async fn the_photo_store_conforms(app: Application) -> laravel::Result<()> {
        let public = storage::fake("public")?;
        public.put("products/aria-front.jpg", "the front").await?;
        public.put("products/aria-side.jpg", "the right").await?;
        public.put("products/nova-front.jpg", "the speaker").await?;
        public.put("logo.svg", "the shop's logo").await?;
        let admin = User::factory().create().await?;

        let fixtures = StoreFixtures::new(
            &admin,
            ["aria-front.jpg", "aria-side.jpg", "nova-front.jpg"],
        )
        .search("aria", ["aria-front.jpg", "aria-side.jpg"])
        .sort(ProductPhoto::size)
        .outside("../logo.svg");
        assert_store_conforms::<ProductPhotos, _>(&app, fixtures).await
    }
    //#endregion resources/record-stores/4
}
