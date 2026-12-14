//! The test samples of docs/rust/testing/forms.md.

mod assert_fields {
    //#region testing/forms/1
    use app::admin::resources::ProductResource;
    use app::models::User;
    use halogen::testing::prelude::*;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn a_sku_is_required_and_short(app: Application) -> laravel::Result<()> {
        let admin = User::factory().create().await?;

        let page = app
            .halogen()
            .create::<ProductResource>()
            .acting_as(&admin)
            .await
            .assert_halogen();
        page.assert_form_field_exists("sku")
            .assert_form_field_exists("category_id")
            .assert_form_field_visible("featured");
        let sku = page.form_field("sku");
        assert_eq!(sku["required"], true);
        assert_eq!(sku["maxLength"], 32);
        Ok(())
    }
    //#endregion testing/forms/1
}

mod fetch_relationship_selects_options {
    //#region testing/forms/2
    use app::admin::resources::OrderResource;
    use app::models::{Customer, User};
    use halogen::schema::SelectOption;
    use halogen::testing::prelude::*;
    use laravel::model::create;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn the_customer_select_finds_a_customer_by_name(
        app: Application,
    ) -> laravel::Result<()> {
        let staff = User::factory().staff().create().await?;
        let mai = create!(Customer::factory() { name: "Mai Pham" }).await?;
        create!(Customer::factory() { name: "Sam Rivera" }).await?;

        let options = app
            .halogen()
            .search("mai")
            .options::<OrderResource>("customer_id")
            .acting_as(&staff)
            .await
            .assert_options();
        assert_eq!(options, [SelectOption::new(mai.id.to_string(), "Mai Pham")]);
        Ok(())
    }
    //#endregion testing/forms/2
}

mod upload_file {
    //#region testing/forms/3
    use app::admin::resources::ProductResource;
    use app::models::{Product, User};
    use halogen::testing::prelude::*;
    use laravel::db::Json;
    use laravel::http::client::Attachment;
    use laravel::storage;
    use laravel::testing::prelude::*;

    /// The product's Edit form as it opens, with the fields that its save requires.
    fn edit_of(product: &Product) -> FormData<Product> {
        FormData::new()
            .set(Product::name, &product.name)
            .set(Product::slug, &product.slug)
            .set(Product::sku, &product.sku)
            .set(Product::price, product.price.clone())
            .set(Product::category_id, product.category_id)
    }

    #[laravel::test]
    async fn an_admin_adds_a_photo_to_a_product(app: Application) -> laravel::Result<()> {
        let public = storage::fake("public")?;
        let admin = User::factory().create().await?;
        let product = Product::factory().create().await?;

        let uploaded = app
            .halogen()
            .edit_upload::<ProductResource>(
                &product.slug,
                "images",
                Attachment::fake_image("aria.png", 800, 800),
            )
            .acting_as(&admin)
            .await;
        let token = uploaded.assert_upload_token();

        app.halogen()
            .update::<ProductResource>(
                &product.slug,
                edit_of(&product).set(Product::images, Json(vec![token])),
            )
            .acting_as(&admin)
            .with_cookies_from(&uploaded)
            .await
            .assert_redirect_contains("/edit");

        let images = Product::find_or_fail(product.id)
            .await?
            .images
            .expect("the product's photos");
        assert!(images.0[0].starts_with("products/"), "{:?}", images.0);
        public.assert_exists(&images.0[0]).await;
        Ok(())
    }
    //#endregion testing/forms/3
}
