//! The test samples of docs/reference/commands.md.

mod halogendoctor {
    //#region reference/commands/17
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn the_shop_passes_the_doctor(app: Application) {
        app.command("halogen:doctor --strict")
            .await
            .assert_successful();
    }
    //#endregion reference/commands/17
}
