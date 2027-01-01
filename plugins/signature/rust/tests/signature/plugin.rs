//! The plugin conforms to the panel's plugin contract, gives its elements the props that they read in the panel's
//! language, and takes a private disk that signs URLs alone.

use std::collections::HashMap;

use halogen::testing::prelude::*;
use halogen::testing::{FieldPath, assert_custom_props, assert_plugin_conforms};
use halogen_react::React;
use halogen_signature::{CheckUser, Signatures};
use laravel::Application;
use laravel::testing::prelude::*;
use serde_json::Value;

use crate::{ADA, DeliveryResource, Member, application, create, integer_signatures, panel, signatures};

const WORDS: &str = include_str!("../../lang/vi.json");

#[test]
fn the_plugin_conforms() {
    assert_plugin_conforms::<CheckUser, React>(Signatures::new());
    assert_plugin_conforms::<CheckUser, React>(Signatures::new().disk("local").directory("/receipts/"));
}

#[test]
fn the_elements_get_the_props_that_they_read() {
    let panel = panel(signatures());
    assert_custom_props(
        &panel,
        "SignaturePad",
        include_str!("../../resources/js/halogen/signature-pad.schema.json"),
    );
    assert_custom_props(
        &panel,
        "SignatureEntry",
        include_str!("../../resources/js/halogen/signature-entry.schema.json"),
    );
}

#[laravel::test(app = create)]
async fn the_panel_serves_the_plugins_module(app: Application) {
    app.get("/vendor/signature-panel/signature.js").await.assert_ok();
}

fn create_with_everybodys_disk() -> Application {
    application(panel(signatures().disk("public")), integer_signatures())
}

#[laravel::test(app = create_with_everybodys_disk)]
#[should_panic(expected = "anybody reads the files of the disk `public`")]
async fn the_boot_fails_with_a_disk_that_everybody_reads(_app: Application) {
    unreachable!("the application boots before the test");
}

fn create_without_the_disk() -> Application {
    application(panel(signatures().disk("attic")), integer_signatures())
}

#[laravel::test(app = create_without_the_disk)]
#[should_panic(expected = "the application has no disk named `attic`")]
async fn the_boot_fails_without_the_disk(_app: Application) {
    unreachable!("the application boots before the test");
}

fn create_in_vietnamese() -> Application {
    application(panel(signatures()).locale("vi"), integer_signatures())
}

#[laravel::test(app = create_in_vietnamese)]
async fn the_field_speaks_the_panels_language(app: Application) -> laravel::Result<()> {
    let page = app
        .halogen::<Member>()
        .create::<DeliveryResource>()
        .acting_as(&ADA)
        .await
        .assert_ok()
        .assert_halogen();
    let props = page
        .resource::<DeliveryResource>()
        .form_field(FieldPath::related_value("receipt"))["props"]
        .clone();
    assert_eq!(props["locale"], "vi");
    assert_eq!(props["timeZone"], "Asia/Ho_Chi_Minh");

    let words: HashMap<String, String> = serde_json::from_str(WORDS)?;
    let labels = props["labels"].as_object().expect("the labels");
    assert_eq!(labels["useName"], "Dùng tên làm chữ ký");
    for (name, label) in labels {
        assert!(
            words.values().any(|word| Value::from(word.as_str()) == *label),
            "`{name}` reads {label}"
        );
    }
    Ok(())
}
