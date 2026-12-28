//! `make:halogen-resource` on The Forge's own models, against the tables that the test's
//! database migrated. Every generator's output and flags are tested in `rust/halogen`.

use std::fs;
use std::path::PathBuf;

use laravel::testing::prelude::*;

/// The application that the generators write into.
fn base() -> PathBuf {
    std::env::temp_dir().join(format!("halogen-demo-generate-{}", std::process::id()))
}

/// The demo's application, whose test database has The Forge's migrated tables, with its generators
/// writing into `base()`.
fn with_tables() -> Application {
    let base = base();
    let _ = fs::remove_dir_all(&base);
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    // The asset module's chunks too, since the panel refuses a manifest that lists a chunk that isn't there.
    let extensions = fs::read_dir(root.join("public/build/halogen-extensions"))
        .unwrap()
        .map(|entry| entry.unwrap().path());
    for source in extensions.chain([root.join("public/build/halogen/theme.css")]) {
        let target = base.join(source.strip_prefix(&root).unwrap());
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        fs::copy(source, target).unwrap();
    }
    app::testing::configure()
        .with_env("APP_BASE_PATH", base.to_string_lossy())
        .create()
}

/// `make:halogen-resource` on the magazine's own venues and meetups, whose tables the test's database migrated: the lengths,
/// unique indexes and long text come from the tables, and the list and JSON columns get their fields or a note.
#[laravel::test(app = with_tables)]
async fn a_resource_reads_the_tables_and_fills_the_list_and_json_columns_in(app: Application) {
    let base = base();
    for (file, contents) in [
        ("rustfmt.toml", "max_width = 120\n"),
        ("src/lib.rs", "pub mod admin;\npub mod models;\n"),
        ("src/admin/mod.rs", "pub mod resources;\n\nuse halogen::Panel;\n"),
        (
            "src/models/mod.rs",
            "mod agenda_item;\nmod meetup;\nmod user;\nmod venue;\n\npub use agenda_item::{AgendaItem, \
             AgendaItemPolicy};\npub use meetup::{Audience, Level, Meetup, MeetupKind, MeetupPolicy, Speaker};\npub \
             use user::User;\npub use venue::{Amenity, Venue, VenuePolicy};\n",
        ),
        (
            "src/models/agenda_item.rs",
            include_str!("../src/models/agenda_item.rs"),
        ),
        ("src/models/venue.rs", include_str!("../src/models/venue.rs")),
        ("src/models/meetup.rs", include_str!("../src/models/meetup.rs")),
        (
            "src/models/user.rs",
            "#[model]\npub struct User {\n    pub id: i64,\n    pub name: String,\n    pub email: String,\n}\n",
        ),
    ] {
        let path = base.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, contents).unwrap();
    }
    let unwrapped = |file: &str| -> String {
        let source = fs::read_to_string(base.join(file)).unwrap();
        source.split_whitespace().collect()
    };
    let has = |code: &str, line: &str| {
        let line: String = line.split_whitespace().collect();
        assert!(code.contains(&line), "{line} in {code}");
    };
    // SQLite's `varchar` keeps no length.
    let max_length = |length: usize| {
        if cfg!(feature = "sqlite") {
            String::new()
        } else {
            format!(".max_length({length})")
        }
    };

    // The name and the country code are `varchar(255)` and `varchar(2)`; the amenities are four options, and the
    // details a map of text.
    app.command("make:halogen-resource Venue").await.assert_successful();
    let venues = unwrapped("src/admin/resources/venues.rs");
    for line in [
        format!("TextInput::new(Venue::name).required(){},", max_length(255)),
        format!("TextInput::new(Venue::country_code).required(){},", max_length(2)),
        format!("TextInput::new(Venue::postal_code){},", max_length(255)),
        "CheckboxList::new(Venue::amenities).enum_options(),".to_owned(),
        "KeyValue::new(Venue::details),".to_owned(),
    ] {
        has(&venues, &line);
    }

    // A resource gets a manager of the records that a resource of their own bounds.
    app.command("make:halogen-resource AgendaItem")
        .await
        .assert_successful();

    // The cancellation's reason is `text`, which the form edits in a textarea and the list leaves out, and the
    // description is the editor's document.
    app.command("make:halogen-resource Meetup")
        .await
        .assert_successful()
        .assert_error_output_contains(
            "No form field for `speakers`: the generator writes no field for a list of `Speaker`",
        );
    let meetups = unwrapped("src/admin/resources/meetups.rs");
    for line in [
        format!("TextInput::new(Meetup::title).required(){},", max_length(255)),
        "Textarea::new(Meetup::cancellation_reason),".to_owned(),
        "CheckboxList::new(Meetup::audiences).enum_options(),".to_owned(),
        "RichEditor::new(Meetup::description),".to_owned(),
        "KeyValue::new(Meetup::slide_names),".to_owned(),
    ] {
        has(&meetups, &line);
    }
    assert!(
        !meetups.contains("TextColumn::new(Meetup::cancellation_reason)"),
        "{meetups}"
    );
    // The agenda's manager reads its related model's table too.
    has(
        &unwrapped("src/admin/relation_managers/agenda_items.rs"),
        &format!("TextInput::new(AgendaItem::title).required(){},", max_length(255)),
    );

    // The email's unique index makes the field check it.
    app.command("make:halogen-resource User").await.assert_successful();
    has(
        &unwrapped("src/admin/resources/users.rs"),
        &format!(
            "TextInput::new(User::email).email().required(){}.unique(),",
            max_length(255)
        ),
    );
    let _ = fs::remove_dir_all(&base);
}
