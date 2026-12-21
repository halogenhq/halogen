//! Samples for docs/test-and-deploy/test-resources.md.

mod assert_fields {
    //#region test-and-deploy/test-resources/forms-1
    use app::admin::resources::ProductResource;
    use app::models::{Product, User};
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
            .assert_halogen()
            .resource::<ProductResource>();
        page.assert_form_field_exists(Product::sku)
            .assert_form_field_exists(Product::category_id)
            .assert_form_field_visible(Product::featured);
        let sku = page.form_field(Product::sku);
        assert_eq!(sku["required"], true);
        assert_eq!(sku["maxLength"], 32);
        Ok(())
    }
    //#endregion test-and-deploy/test-resources/forms-1
}

mod fetch_relationship_selects_options {
    //#region test-and-deploy/test-resources/forms-2
    use app::admin::resources::OrderResource;
    use app::models::{Customer, Order, User};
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
            .options::<OrderResource>(Order::customer_id)
            .acting_as(&staff)
            .await
            .assert_options();
        assert_eq!(options, [SelectOption::new(mai.id.to_string(), "Mai Pham")]);
        Ok(())
    }
    //#endregion test-and-deploy/test-resources/forms-2
}

mod upload_file {
    //#region test-and-deploy/test-resources/forms-3
    use app::admin::resources::ProductResource;
    use app::models::{Product, User};
    use halogen::testing::prelude::*;
    use laravel::db::Json;
    use laravel::http::client::Attachment;
    use laravel::storage;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn an_admin_adds_a_photo_to_a_product(app: Application) -> laravel::Result<()> {
        let public = storage::fake("public")?;
        let admin = User::factory().create().await?;
        let product = Product::factory().create().await?;

        let edit = app
            .halogen()
            .edit::<ProductResource>(&product.slug)
            .acting_as(&admin)
            .await
            .assert_halogen()
            .resource::<ProductResource>();
        let uploaded = app
            .halogen()
            .edit_upload::<ProductResource>(
                &product.slug,
                Product::images,
                Attachment::fake_image("aria.png", 800, 800),
            )
            .acting_as(&admin)
            .await;
        let token = uploaded.assert_upload_token();

        app.halogen()
            .update::<ProductResource>(
                &product.slug,
                edit.submitted().set(Product::images, Json(vec![token])),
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
    //#endregion test-and-deploy/test-resources/forms-3
}
