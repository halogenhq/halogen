//! The Forge formats numbers in the catalog's language. This panel keeps the two preferences separate.

use halogen::testing::prelude::*;
use halogen::{Panel, any_user};
use laravel::testing::prelude::*;

pub mod support;

use support::renderer::Fixture;
use support::{EDITOR, User, WRITER};

fn create() -> Application {
    support::create(
        Panel::new(any_user::<User>)
            .renderer::<Fixture>()
            .locale("vi")
            .formatting_locale("en-GB")
            .formatting_locale_with(|_, user| {
                user.map(|user| (if user.is_editor { "de-DE" } else { "not a tag" }).to_owned())
            }),
    )
}

#[laravel::test(app = create)]
async fn a_readers_number_format_overrides_the_panels_only_for_a_valid_tag(app: Application) {
    app.get("/admin/login")
        .await
        .assert_ok()
        .assert_halogen()
        .equals("panel.locale", "vi")
        .equals("panel.formattingLocale", "en-GB");
    for (reader, expected) in [(EDITOR, "de-DE"), (WRITER, "en-GB")] {
        app.get("/admin")
            .acting_as(&reader)
            .await
            .assert_ok()
            .assert_halogen()
            .equals("panel.locale", "vi")
            .equals("panel.formattingLocale", expected);
    }
}

fn create_with_a_lost_placeholder() -> Application {
    support::create(
        Panel::new(any_user::<User>)
            .renderer::<Fixture>()
            .translations("es", r#"{"layout.back": "Volver"}"#),
    )
}

#[laravel::test(app = create_with_a_lost_placeholder)]
async fn the_doctor_names_a_translation_that_lost_a_placeholder(app: Application) {
    app.command("halogen:doctor")
        .await
        .assert_error_output_contains("The `es` translation of \"Back to :title\" lacks `:title`: \"Volver\".");
}
