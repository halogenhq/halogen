//! The test samples of docs/rust/forms/color-picker.md.

mod testing {
    //#region forms/color-picker/6
    use app::admin::resources::CategoryResource;
    use app::models::{Category, User};
    use halogen::testing::prelude::*;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn a_shelfs_accent_is_a_hex_color(app: Application) -> laravel::Result<()> {
        let admin = User::factory().create().await?;
        let audio = Category::factory().create().await?;
        let edit = app.halogen().edit_url::<CategoryResource>(audio.id);
        let save = |color: &str| {
            let input = FormData::new()
                .set(Category::name, &audio.name)
                .set(Category::slug, &audio.slug)
                .set(Category::color, color);
            app.halogen()
                .update::<CategoryResource>(audio.id, input)
                .acting_as(&admin)
                .submitted_from(&edit)
        };

        save("orange")
            .await
            .assert_redirect_back_with_errors(&["color"]);
        save("#ea580c").await.assert_redirect_back_without_errors();
        let audio = Category::find_or_fail(audio.id).await?;
        assert_eq!(audio.color.as_deref(), Some("#ea580c"));
        Ok(())
    }
    //#endregion forms/color-picker/6
}
