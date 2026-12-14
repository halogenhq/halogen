//! The test samples of docs/rust/forms/builder.md.

mod testing {
    //#region forms/builder/6
    use app::models::{BannerBlock, Category, PageBlock, TextBlock, User};
    use app::policies::AdminPolicy;
    use forms_rich_fields::builder::usage::CategoryResource;
    use halogen::Panel;
    use halogen::testing::prelude::*;
    use halogen_react::React;
    use laravel::db::Json;
    use laravel::testing::prelude::*;

    /// The shop's panel with the page's categories, whose page is a builder of blocks.
    /// Shop's `create_with` serves this panel in place of the shop's own. A test of the
    /// app's own panel leaves out `app = ..`, and `#[laravel::test]` serves its app.
    fn with_page_builder() -> Application {
        let panel = Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .resource::<CategoryResource>();
        app::testing::create_with(panel)
    }

    #[laravel::test(app = with_page_builder)]
    async fn a_banner_needs_a_heading(app: Application) -> laravel::Result<()> {
        let admin = User::factory().create().await?;
        let category = Category::factory().create().await?;
        let page = vec![
            PageBlock::Text(TextBlock {
                content: "Sound for every room.".to_owned(),
            }),
            PageBlock::Banner(BannerBlock {
                heading: String::new(),
                subheading: None,
                image: None,
            }),
        ];

        app.halogen()
            .update::<CategoryResource>(
                category.id,
                FormData::new().set(Category::page, Some(Json(page))),
            )
            .acting_as(&admin)
            .await
            .assert_unprocessable()
            .assert_invalid(&["page.1.data.heading"]);
        Ok(())
    }
    //#endregion forms/builder/6
}
