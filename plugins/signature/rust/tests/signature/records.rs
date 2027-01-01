//! A record's signature: a save and an action sign it once, nobody changes it, those who may clear it, and its picture
//! goes with it. A program reads it alone.

use halogen::action::{DeleteAction, ReplicateAction};
use halogen::ai::Scope;
use halogen::events::RecordCreated;
use halogen::testing::prelude::*;
use halogen::testing::{FieldPath, assert_write_event};
use halogen::{AbilitySubject, ModelResource, Panel, PolicyAbility, Resource};
use halogen_signature::{Signature, SignatureValue, SigningMethod};
use laravel::Application;
use laravel::db;
use laravel::http::client::Attachment;
use laravel::stream::TryStreamExt;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use laravel::{event, storage};
use serde_json::Value;

use crate::{
    ADA, BAO, DAN, DOOMED, Delivery, DeliveryResource, HandOver, HandOverInput, Member, Pallet, PalletResource, Parcel,
    ParcelResource, STATEMENT, create, create_with_roles, create_with_ulids, create_with_uuids, receipt,
};

const UNACCEPTED: &str = "Accept the signature first, or clear the name and the box.";
const MISNAMED: &str = "Type the signer's name, in at most 255 characters.";
const TAKEN: &str = "The record is already signed.";
const UNCLEAR: &str = "You may not clear this signature.";

const FIELD: &str = "receipt";

fn picture() -> Attachment {
    Attachment::fake_image("signature.png", 40, 20)
}

/// The paths of the pictures that the disk keeps.
async fn pictures() -> laravel::Result<Vec<String>> {
    storage::disk("local")?.all_files("signatures").try_collect().await
}

/// What the element sends of an accepted signature, and the answer of its upload, whose session the save takes.
async fn signed_by(app: &Application, member: &Member, signer: &str) -> (TestResponse, Value) {
    let uploaded = app
        .halogen::<Member>()
        .upload::<DeliveryResource>(FieldPath::related_value(FIELD), picture())
        .acting_as(member)
        .await;
    let value = json!({ "signer": signer, "method": "drawn", "upload": uploaded.assert_upload_token() });
    (uploaded, value)
}

async fn create_signed(app: &Application, title: &str) -> laravel::Result<Delivery> {
    let (session, receipt) = signed_by(app, &ADA, "Nguyễn Thị Ánh").await;
    app.halogen::<Member>()
        .store_raw::<DeliveryResource>(json!({ "title": title, "receipt": receipt }))
        .acting_as(&ADA)
        .with_cookies_from(&session)
        .await
        .assert_redirect();
    latest().await
}

async fn create_unsigned(title: &str) -> laravel::Result<Delivery> {
    Delivery::create().title(title).await
}

async fn latest() -> laravel::Result<Delivery> {
    Delivery::query().order_by(Delivery::id.desc()).first_or_fail().await
}

/// Saves `receipt` in the edit form, in the session of its upload when it has one.
async fn save(
    app: &Application,
    member: &Member,
    delivery: &Delivery,
    title: &str,
    receipt: Value,
    session: Option<&TestResponse>,
) -> TestResponse {
    let mut request = app
        .halogen::<Member>()
        .update_raw::<DeliveryResource>(delivery.id, json!({ "title": title, "receipt": receipt }))
        .acting_as(member);
    if let Some(session) = session {
        request = request.with_cookies_from(session);
    }
    request.await
}

async fn sign(app: &Application, delivery: &Delivery, signer: &str) -> TestResponse {
    let (session, receipt) = signed_by(app, &ADA, signer).await;
    save(app, &ADA, delivery, &delivery.title, receipt, Some(&session)).await
}

/// What `member`'s edit page reads of the signature, and the record's version.
async fn opened(app: &Application, member: &Member, delivery: &Delivery) -> (Value, String) {
    let page = app
        .halogen::<Member>()
        .edit::<DeliveryResource>(delivery.id)
        .acting_as(member)
        .await
        .assert_ok()
        .assert_halogen();
    let held = page.prop("record.receipt").cloned().unwrap_or_default();
    let version = page
        .prop("record.$version")
        .and_then(Value::as_str)
        .expect("the record's version");
    (held, version.to_owned())
}

async fn signer_of(delivery: &Delivery) -> laravel::Result<Option<String>> {
    Ok(receipt().find(delivery).await?.map(|signed| signed.signer))
}

fn keys(value: &Value) -> Vec<&str> {
    let mut keys: Vec<&str> = value
        .as_object()
        .expect("an object")
        .keys()
        .map(String::as_str)
        .collect();
    keys.sort_unstable();
    keys
}

#[laravel::test(app = create)]
async fn the_field_signs_a_record(app: Application) -> laravel::Result<()> {
    let _local = storage::fake("local")?;
    let (session, value) = signed_by(&app, &ADA, "  Nguyễn Thị Ánh ").await;
    app.halogen::<Member>()
        .store_raw::<DeliveryResource>(json!({ "title": "Hanoi round", "receipt": value }))
        .acting_as(&ADA)
        .with_cookies_from(&session)
        .await
        .assert_redirect();

    let delivery = latest().await?;
    let signed = receipt().find(&delivery).await?.expect("the signature");
    assert_eq!(signed.signer, "Nguyễn Thị Ánh");
    assert_eq!(signed.method, SigningMethod::Drawn);
    assert_eq!(signed.statement.as_deref(), Some(STATEMENT));
    assert_eq!(signed.collected_by.as_deref(), Some("1"));
    assert!(signed.picture().await?.starts_with(b"\x89PNG"));
    assert_eq!(pictures().await?.len(), 1);

    let (held, _) = opened(&app, &ADA, &delivery).await;
    assert_eq!(
        keys(&held),
        ["clearable", "id", "method", "signedAt", "signer", "statement", "url"]
    );
    assert_eq!(held["clearable"], true);
    Ok(())
}

#[laravel::test(app = create)]
async fn the_log_tells_the_signers_name_and_not_the_picture(app: Application) -> laravel::Result<()> {
    let _local = storage::fake("local")?;
    let events = event::fake();
    create_signed(&app, "Hanoi round").await?;
    assert_write_event::<RecordCreated>(&events, |event| {
        event
            .changes
            .iter()
            .any(|change| change.field == FIELD && change.old == Value::Null && change.new == "Nguyễn Thị Ánh")
    });
    Ok(())
}

#[laravel::test(app = create)]
async fn an_unsigned_record_saves_and_signs_later(app: Application) -> laravel::Result<()> {
    let _local = storage::fake("local")?;
    app.halogen::<Member>()
        .store_raw::<DeliveryResource>(json!({ "title": "Hanoi round", "receipt": null }))
        .acting_as(&ADA)
        .await
        .assert_redirect();
    let delivery = latest().await?;
    assert!(!receipt().is_signed(&delivery).await?);

    let (session, mut value) = signed_by(&app, &ADA, "Mai").await;
    value["method"] = json!("typed");
    save(&app, &ADA, &delivery, "Hanoi round", value, Some(&session))
        .await
        .assert_redirect();
    let signed = receipt().find(&delivery).await?.expect("the signature");
    assert_eq!(signed.method, SigningMethod::Typed);
    Ok(())
}

#[laravel::test(app = create)]
async fn a_signature_that_nobody_accepted_is_refused(app: Application) -> laravel::Result<()> {
    let _local = storage::fake("local")?;
    let (session, value) = signed_by(&app, &ADA, "Mai").await;
    let named = |signer: &str| {
        let mut value = value.clone();
        value["signer"] = json!(signer);
        value
    };
    for (receipt, why) in [
        (json!({ "signer": "Mai" }), UNACCEPTED),
        (json!({ "signer": "" }), UNACCEPTED),
        (named(" "), MISNAMED),
        (named(&"a".repeat(256)), MISNAMED),
        (
            json!({ "signer": "Mai", "method": "drawn", "upload": "a-token" }),
            "The signature's upload is gone. Sign again.",
        ),
        (
            json!({ "id": 1, "signer": "Mai" }),
            "The signature isn't the one that the record holds.",
        ),
    ] {
        app.halogen::<Member>()
            .store_raw::<DeliveryResource>(json!({ "title": "Hanoi round", "receipt": receipt }))
            .acting_as(&ADA)
            .with_cookies_from(&session)
            .await
            .assert_invalid_messages(&[(FIELD, why)]);
    }
    app.assert_database_count("deliveries", 0).await;
    assert!(pictures().await?.is_empty());
    Ok(())
}

#[laravel::test(app = create)]
async fn the_field_takes_a_small_png_alone(app: Application) -> laravel::Result<()> {
    let _local = storage::fake("local")?;
    let upload = async |member: &Member, file: Attachment| {
        app.halogen::<Member>()
            .upload::<DeliveryResource>(FieldPath::related_value(FIELD), file)
            .acting_as(member)
            .await
    };
    upload(&ADA, Attachment::from_data("Mai", "signature.txt"))
        .await
        .assert_unprocessable();
    let mut large = b"\x89PNG\r\n\x1a\n".to_vec();
    large.resize(513 * 1024, 0);
    upload(&ADA, Attachment::from_data(large, "signature.png"))
        .await
        .assert_unprocessable();
    upload(&BAO, picture()).await.assert_forbidden();
    Ok(())
}

#[laravel::test(app = create)]
async fn nobody_changes_a_signature(app: Application) -> laravel::Result<()> {
    let _local = storage::fake("local")?;
    let delivery = create_signed(&app, "Hanoi round").await?;
    let (held, _) = opened(&app, &DAN, &delivery).await;
    assert_eq!(held["clearable"], false);

    let (session, another) = signed_by(&app, &DAN, "Somebody else").await;
    save(&app, &DAN, &delivery, "Hanoi evening", another, Some(&session))
        .await
        .assert_invalid_messages(&[(FIELD, TAKEN)]);
    let mut forged = held.clone();
    forged["signer"] = json!("Somebody else");
    save(&app, &DAN, &delivery, "Hanoi evening", forged, None)
        .await
        .assert_invalid_messages(&[(FIELD, TAKEN)]);
    save(&app, &DAN, &delivery, "Hanoi evening", Value::Null, None)
        .await
        .assert_invalid_messages(&[(FIELD, UNCLEAR)]);
    assert_eq!(Delivery::find_or_fail(delivery.id).await?.title, "Hanoi round");

    save(&app, &DAN, &delivery, "Hanoi evening", held, None)
        .await
        .assert_redirect();
    assert_eq!(Delivery::find_or_fail(delivery.id).await?.title, "Hanoi evening");
    assert_eq!(signer_of(&delivery).await?.as_deref(), Some("Nguyễn Thị Ánh"));
    assert_eq!(pictures().await?.len(), 1);
    Ok(())
}

#[laravel::test(app = create)]
async fn who_has_the_ability_clears_a_signature_and_signs_again(app: Application) -> laravel::Result<()> {
    let _local = storage::fake("local")?;
    let delivery = create_signed(&app, "Hanoi round").await?;
    save(&app, &ADA, &delivery, "Hanoi round", Value::Null, None)
        .await
        .assert_redirect();
    assert_eq!(signer_of(&delivery).await?, None);
    assert!(pictures().await?.is_empty());

    sign(&app, &delivery, "Mai").await.assert_redirect();
    // In one save too, where the field is required.
    sign(&app, &delivery, "Hoa").await.assert_redirect();
    assert_eq!(signer_of(&delivery).await?.as_deref(), Some("Hoa"));
    assert_eq!(pictures().await?.len(), 1);

    let closed = create_signed(&app, "Closed").await?;
    save(&app, &ADA, &closed, "Closed", Value::Null, None)
        .await
        .assert_invalid_messages(&[(FIELD, UNCLEAR)]);
    Ok(())
}

#[laravel::test(app = create_with_roles)]
async fn a_role_decides_who_clears_a_signature_before_the_policy(app: Application) -> laravel::Result<()> {
    let _local = storage::fake("local")?;
    let panel = laravel::resolve::<Panel<Member>>().await?;
    assert!(panel.abilities().iter().any(|listed| {
        listed.subject() == &AbilitySubject::Resource("deliveries".to_owned())
            && listed.ability() == PolicyAbility::of_record("DeliveryPolicy", "clear_signature")
    }));

    let delivery = create_signed(&app, "Hanoi round").await?;
    let (held, _) = opened(&app, &ADA, &delivery).await;
    assert_eq!(held["clearable"], false);
    save(&app, &ADA, &delivery, "Hanoi round", Value::Null, None)
        .await
        .assert_invalid_messages(&[(FIELD, UNCLEAR)]);
    assert!(receipt().is_signed(&delivery).await?);

    let (held, _) = opened(&app, &DAN, &delivery).await;
    assert_eq!(held["clearable"], true);
    save(&app, &DAN, &delivery, "Hanoi round", Value::Null, None)
        .await
        .assert_redirect();
    assert!(!receipt().is_signed(&delivery).await?);
    Ok(())
}

#[laravel::test(app = create)]
async fn a_save_that_fails_leaves_no_picture_and_loses_none(app: Application) -> laravel::Result<()> {
    let _local = storage::fake("local")?;
    let (session, value) = signed_by(&app, &ADA, "Mai").await;
    app.halogen::<Member>()
        .store_raw::<DeliveryResource>(json!({ "title": DOOMED, "receipt": value }))
        .acting_as(&ADA)
        .with_cookies_from(&session)
        .await;
    app.assert_database_count("deliveries", 0).await;
    assert!(pictures().await?.is_empty());

    let delivery = create_signed(&app, "Hanoi round").await?;
    let held = pictures().await?;
    save(&app, &ADA, &delivery, DOOMED, Value::Null, None).await;
    assert!(receipt().is_signed(&delivery).await?);
    assert_eq!(pictures().await?, held);
    Ok(())
}

#[laravel::test(app = create)]
async fn an_action_signs_the_record(app: Application) -> laravel::Result<()> {
    let _local = storage::fake("local")?;
    let delivery = create_unsigned("Hanoi round").await?;
    let upload = async || {
        app.halogen::<Member>()
            .action_upload::<DeliveryResource, HandOver>(delivery.id, HandOverInput::receipt, picture())
            .acting_as(&DAN)
            .await
    };
    let run = async |session: &TestResponse, signer: &str, method: Option<SigningMethod>, late: bool| {
        let receipt = SignatureValue {
            signer: signer.to_owned(),
            method,
            upload: method.map(|_| session.assert_upload_token()),
            ..SignatureValue::default()
        };
        app.halogen::<Member>()
            .call_action::<DeliveryResource, HandOver>(delivery.id, HandOverInput { receipt, late })
            .acting_as(&DAN)
            .with_cookies_from(session)
            .await
    };
    let session = upload().await;
    run(&session, "Mai", None, false)
        .await
        .assert_invalid_messages(&[(FIELD, UNACCEPTED)]);
    let kept = Delivery::find_or_fail(delivery.id).await?;
    assert_eq!(kept.title, "Hanoi round", "the action never ran");

    run(&session, "Mai", Some(SigningMethod::Drawn), true).await;
    assert_eq!(signer_of(&delivery).await?, None);
    // The application deletes the picture once it sees the rollback.
    for _ in 0..100 {
        if pictures().await?.is_empty() {
            break;
        }
        laravel::task::sleep(20.milliseconds()).await;
    }
    assert!(pictures().await?.is_empty());

    // The upload waits for the user to run the action again.
    run(&session, "Mai", Some(SigningMethod::Drawn), false)
        .await
        .assert_redirect();
    let signed = receipt().find(&delivery).await?.expect("the signature");
    assert_eq!(signed.signer, "Mai");
    assert_eq!(signed.collected_by.as_deref(), Some("3"));

    let session = upload().await;
    run(&session, "Hoa", Some(SigningMethod::Drawn), false)
        .await
        .assert_invalid_messages(&[(FIELD, TAKEN)]);
    assert_eq!(pictures().await?.len(), 1);
    Ok(())
}

#[laravel::test(app = create)]
async fn who_acts_as_another_collects_a_signature(app: Application) -> laravel::Result<()> {
    let _local = storage::fake("local")?;
    let delivery = create_unsigned("Hanoi round").await?;
    let uploaded = app
        .halogen::<Member>()
        .upload::<DeliveryResource>(FieldPath::related_value(FIELD), picture())
        .acting_as(&DAN)
        .impersonated_by(&ADA)
        .await;
    let value = json!({ "signer": "Mai", "method": "drawn", "upload": uploaded.assert_upload_token() });
    save(&app, &DAN, &delivery, &delivery.title, value, Some(&uploaded))
        .await
        .assert_redirect();

    let signed = receipt().find(&delivery).await?.expect("the signature");
    assert_eq!(
        (signed.signer.as_str(), signed.collected_by.as_deref()),
        ("Mai", Some("1"))
    );
    Ok(())
}

#[laravel::test(app = create)]
async fn a_deleted_records_signature_goes_with_its_picture(app: Application) -> laravel::Result<()> {
    let _local = storage::fake("local")?;
    let kept = create_signed(&app, "Hue round").await?;
    let delivery = create_signed(&app, "Hanoi round").await?;
    app.halogen::<Member>()
        .call_action::<DeliveryResource, DeleteAction>(delivery.id, ())
        .acting_as(&ADA)
        .await
        .assert_redirect();
    app.assert_database_count("deliveries", 1).await;
    app.assert_database_count("halogen_signatures", 1).await;
    assert!(receipt().is_signed(&kept).await?);
    assert_eq!(pictures().await?.len(), 1);

    receipt().clear(&kept).await?;
    app.assert_database_empty("halogen_signatures").await;
    assert!(pictures().await?.is_empty());
    Ok(())
}

#[laravel::test(app = create)]
async fn a_copy_is_unsigned(app: Application) -> laravel::Result<()> {
    let _local = storage::fake("local")?;
    let delivery = create_signed(&app, "Hanoi round").await?;
    app.halogen::<Member>()
        .call_action::<DeliveryResource, ReplicateAction>(delivery.id, ())
        .acting_as(&ADA)
        .await;
    let copy = latest().await?;
    assert_ne!(copy.id, delivery.id);
    assert!(!receipt().is_signed(&copy).await?);
    assert!(receipt().is_signed(&delivery).await?);
    Ok(())
}

#[laravel::test(app = create)]
async fn a_link_to_the_picture_is_signed_and_expires(app: Application) -> laravel::Result<()> {
    let _local = storage::fake("local")?;
    let delivery = create_signed(&app, "Hanoi round").await?;
    let (held, version) = opened(&app, &ADA, &delivery).await;
    let link = held["url"].as_str().expect("a link");
    app.get(link).await.assert_ok();
    let (bare, _) = link.split_once('?').expect("a signed link");
    app.get(bare).await.assert_not_found();
    app.travel(31.minutes());
    app.get(link).await.assert_not_found();

    // The link differs from the one that the form was opened with, and nothing else does.
    let (_, same) = opened(&app, &ADA, &delivery).await;
    assert_eq!(same, version);
    app.halogen::<Member>()
        .versions([(delivery.id, version)])
        .update_raw::<DeliveryResource>(delivery.id, json!({ "title": "Hanoi evening", "receipt": held }))
        .acting_as(&ADA)
        .await;
    assert_eq!(Delivery::find_or_fail(delivery.id).await?.title, "Hanoi evening");
    Ok(())
}

#[laravel::test(app = create)]
async fn the_view_page_the_list_and_the_filter_show_who_signed(app: Application) -> laravel::Result<()> {
    let _local = storage::fake("local")?;
    let signed = create_signed(&app, "Hanoi round").await?;
    let unsigned = create_unsigned("Hue round").await?;
    for (delivery, signer) in [(&signed, json!("Nguyễn Thị Ánh")), (&unsigned, Value::Null)] {
        let page = app
            .halogen::<Member>()
            .show::<DeliveryResource>(delivery.id)
            .acting_as(&ADA)
            .await
            .assert_ok()
            .assert_halogen();
        let held = page.prop("record.receipt").cloned().unwrap_or_default();
        assert_eq!(held["signer"], signer);
    }

    for (is_signed, shown) in [(true, signed.id), (false, unsigned.id)] {
        app.halogen::<Member>()
            .filter_named(FIELD, is_signed)
            .index::<DeliveryResource>()
            .acting_as(&ADA)
            .await
            .assert_ok()
            .assert_halogen()
            .assert_count_table_records(1)
            .assert_can_see_table_records([shown]);
    }

    let page = app
        .halogen::<Member>()
        .index::<DeliveryResource>()
        .acting_as(&ADA)
        .await
        .assert_halogen();
    let cell = format!("lazyStates.{}.receipt.0", signed.id);
    let images = page.reload_only(&["lazyStates"]).await;
    images.equals(&format!("{cell}.name"), "Nguyễn Thị Ánh");
    let link = images.prop(&format!("{cell}.url")).and_then(Value::as_str);
    assert!(link.is_some_and(|link| link.contains("signature=")), "{link:?}");
    Ok(())
}

#[laravel::test(app = create)]
async fn a_program_reads_a_signature_and_never_signs_or_clears_one(app: Application) -> laravel::Result<()> {
    let _local = storage::fake("local")?;
    let signed = create_signed(&app, "Hanoi round").await?;
    let unsigned = create_unsigned("Hue round").await?;
    let program = app.halogen::<Member>().api(&ADA).scopes([Scope::Read, Scope::Write]);
    let write = async |id: i64, values: Value| {
        let read = program.get::<DeliveryResource>(id).await;
        let version = read.header("etag").expect("the delivery's ETag").to_owned();
        program
            .patch::<DeliveryResource>(id, values)
            .header("if-match", version)
            .await
    };

    let held = program.get::<DeliveryResource>(signed.id).await.json()["receipt"].clone();
    assert_eq!(keys(&held), ["id", "method", "signedAt", "signer", "statement"]);
    write(signed.id, json!({ "receipt": null }))
        .await
        .assert_problem(422, "/receipt");
    write(
        unsigned.id,
        json!({ "receipt": { "signer": "Mai", "method": "typed", "upload": "a-token" } }),
    )
    .await
    .assert_problem(422, "/receipt");
    write(signed.id, json!({ "title": "Hanoi evening", "receipt": held }))
        .await
        .assert_ok();
    assert_eq!(signer_of(&signed).await?.as_deref(), Some("Nguyễn Thị Ánh"));
    assert_eq!(signer_of(&unsigned).await?, None);
    Ok(())
}

/// Creates an unsigned record of `R` and a signed one, and filters the one from the other.
async fn sign_one<R>(app: &Application) -> laravel::Result<()>
where
    R: Resource<Member> + ModelResource + Default,
{
    let uploaded = app
        .halogen::<Member>()
        .upload::<R>(FieldPath::related_value(FIELD), picture())
        .acting_as(&ADA)
        .await;
    let receipt = json!({ "signer": "Mai", "method": "drawn", "upload": uploaded.assert_upload_token() });
    for (title, receipt) in [("Lamps", Value::Null), ("Books", receipt)] {
        app.halogen::<Member>()
            .store_raw::<R>(json!({ "title": title, "receipt": receipt }))
            .acting_as(&ADA)
            .with_cookies_from(&uploaded)
            .await
            .assert_redirect();
    }
    let page = app
        .halogen::<Member>()
        .filter_named(FIELD, true)
        .index::<R>()
        .acting_as(&ADA)
        .await
        .assert_ok()
        .assert_halogen();
    page.assert_count_table_records(1);
    page.equals("records.data.0.title", "Books");
    Ok(())
}

#[laravel::test(app = create_with_uuids)]
async fn a_record_with_a_uuid_signs_and_keeps_it_in_the_trash(app: Application) -> laravel::Result<()> {
    let _local = storage::fake("local")?;
    sign_one::<ParcelResource>(&app).await?;
    let parcel = Parcel::query()
        .filter(Parcel::title.eq("Books"))
        .first_or_fail()
        .await?;
    assert!(Signature::<Parcel>::new(FIELD).is_signed(&parcel).await?);
    app.halogen::<Member>()
        .edit::<ParcelResource>(parcel.id)
        .acting_as(&ADA)
        .await
        .assert_halogen()
        .equals("record.receipt.signer", "Mai");

    app.halogen::<Member>()
        .call_action::<ParcelResource, DeleteAction>(parcel.id, ())
        .acting_as(&ADA)
        .await
        .assert_redirect();
    let parcel = Parcel::find_or_fail(parcel.id).await?;
    assert!(parcel.deleted_at.is_some());
    assert!(Signature::<Parcel>::new(FIELD).is_signed(&parcel).await?);
    assert_eq!(pictures().await?.len(), 1, "a parcel in the trash keeps its picture");

    parcel.delete().await?;
    app.assert_database_empty("halogen_signatures").await;
    assert!(pictures().await?.is_empty());
    Ok(())
}

#[laravel::test(app = create_with_ulids)]
async fn a_record_with_a_ulid_signs(app: Application) -> laravel::Result<()> {
    let _local = storage::fake("local")?;
    sign_one::<PalletResource>(&app).await?;
    let pallet = Pallet::query()
        .filter(Pallet::title.eq("Books"))
        .first_or_fail()
        .await?;
    assert!(Signature::<Pallet>::new(FIELD).is_signed(&pallet).await?);
    app.halogen::<Member>()
        .edit::<PalletResource>(pallet.id)
        .acting_as(&ADA)
        .await
        .assert_halogen()
        .equals("record.receipt.signer", "Mai");

    app.halogen::<Member>()
        .call_action::<PalletResource, DeleteAction>(pallet.id, ())
        .acting_as(&ADA)
        .await
        .assert_redirect();
    app.assert_database_empty("halogen_signatures").await;
    assert!(pictures().await?.is_empty());
    Ok(())
}

// Two requests may both find a record unsigned, and the table takes one.
#[laravel::test(app = create)]
async fn the_table_takes_one_signature_of_a_record(app: Application) -> laravel::Result<()> {
    let _local = storage::fake("local")?;
    let delivery = create_signed(&app, "Hanoi round").await?;
    let second = db::transaction(async |_| {
        db::table("halogen_signatures")
            .insert(db::values! {
                record_type: "delivery",
                record_id: delivery.id,
                name: FIELD,
                signer: "Hoa",
                method: "drawn",
                disk: "local",
                path: "signatures/another.png",
                signed_at: laravel::now().timestamp(),
            })
            .await
    })
    .await;
    assert!(second.is_err_and(|error| db::is_unique_violation(&error)));
    Ok(())
}
