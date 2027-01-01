//! The Email texts plugin conforms to the panel's plugin contract, and in an application of its own the team's words go
//! out in each language, the code's go out in place of a text whose tags are gone, each tenant has its own, and a test
//! and a reset do what they say. The tests run on SQLite, or on the database that `DATABASE_URL` names.

use std::collections::BTreeMap;

use halogen::action::ActionName;
use halogen::i18n::Label;
use halogen::rich_content::MergeTagValue;
use halogen::schema::Status;
use halogen::testing::prelude::*;
use halogen::testing::{assert_custom_props, assert_plugin_conforms, plugin_app};
use halogen::{HasLabel, HasOptions, HasTenants, Notification, Panel, Tenant, any_user};
use halogen_email_texts::{DefaultText, EmailText, EmailTexts, EmailTextsUser, ResetText, SendTest, Text, button};
use halogen_react::React;
use laravel::Application;
use laravel::auth::Authenticatable;
use laravel::cache;
use laravel::db::{self, col, values};
use laravel::hash::PasswordHash;
use laravel::lang;
use laravel::mail::{self, Email, Mailable, Message};
use laravel::model::model;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

laravel::db::migrations!(fn fixtures = "tests/migrations");

/// Ada changes the texts, Bao reads them, and Chi does neither.
#[derive(Clone, Debug, Serialize)]
pub struct Editor {
    pub id: i64,
}

const ADA: Editor = Editor { id: 1 };
const BAO: Editor = Editor { id: 2 };
const CHI: Editor = Editor { id: 3 };

impl Authenticatable for Editor {
    type Id = i64;

    fn auth_id(&self) -> i64 {
        self.id
    }

    fn auth_password(&self) -> Option<&PasswordHash> {
        None
    }

    fn remember_token(&self) -> Option<&str> {
        None
    }
}

impl EmailTextsUser for Editor {
    fn can_view_email_texts(&self) -> bool {
        self.id != CHI.id
    }

    fn can_manage_email_texts(&self) -> bool {
        self.id == ADA.id
    }

    fn test_email_address(&self) -> Option<String> {
        Some("ada@example.com".into())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, HasLabel, HasOptions)]
#[serde(rename_all = "snake_case")]
pub enum OrderTag {
    CustomerName,
    OrderNumber,
    TrackButton,
}

pub struct OrderShipped {
    customer: String,
    text: Text<Self>,
}

impl EmailText for OrderShipped {
    type Tag = OrderTag;

    const NAME: &'static str = "order-shipped";
    const REQUIRED_TAGS: &'static [OrderTag] = &[OrderTag::TrackButton];
    const HTML_TAGS: &'static [OrderTag] = &[OrderTag::TrackButton];

    fn label() -> Label {
        "Order shipped".into()
    }

    fn description() -> Option<Label> {
        Some("It goes out as the parcel leaves.".into())
    }

    fn default_text() -> DefaultText {
        if lang::locale().starts_with("vi") {
            DefaultText::new("Đơn {{ order_number }} đã đi", "<p>{{ track_button }}</p>")
        } else {
            DefaultText::new(
                "Order {{ order_number }} is on its way",
                "<p>Hi {{ customer_name }},</p><p>{{ track_button }}</p>",
            )
        }
    }

    fn value(&self, tag: OrderTag) -> laravel::Result<MergeTagValue> {
        match tag {
            OrderTag::CustomerName => Ok(self.customer.as_str().into()),
            OrderTag::OrderNumber => Ok("#7".into()),
            OrderTag::TrackButton => button("Track", "https://example.com/track?a=1&b=2"),
        }
    }

    async fn sample(text: Text<Self>) -> laravel::Result<Self> {
        Ok(Self {
            customer: "Sample".into(),
            text,
        })
    }
}

impl Mailable for OrderShipped {
    fn build(&self) -> laravel::Result<Message> {
        self.text.message(self)
    }
}

/// An email whose tags have no value.
pub struct Broken(Text<Self>);

impl EmailText for Broken {
    type Tag = OrderTag;

    const NAME: &'static str = "broken";

    fn label() -> Label {
        "Broken".into()
    }

    fn default_text() -> DefaultText {
        DefaultText::new("Broken {{ order_number }}", "<p>Broken</p>")
    }

    fn value(&self, _tag: OrderTag) -> laravel::Result<MergeTagValue> {
        Err(laravel::Error::msg("no value"))
    }

    async fn sample(text: Text<Self>) -> laravel::Result<Self> {
        Ok(Self(text))
    }
}

impl Mailable for Broken {
    fn build(&self) -> laravel::Result<Message> {
        self.0.message(self)
    }
}

#[model(route_key = "slug")]
pub struct Team {
    pub id: i64,
    pub name: String,
    pub slug: String,
}

impl Tenant for Team {
    fn name(&self) -> String {
        self.name.clone()
    }
}

impl HasTenants<Team> for Editor {
    async fn tenants(&self) -> laravel::Result<Vec<Team>> {
        Team::query().order_by(Team::id.asc()).get().await
    }

    async fn can_access_tenant(&self, _team: &Team) -> laravel::Result<bool> {
        Ok(true)
    }
}

fn emails() -> EmailTexts<Editor> {
    EmailTexts::default()
        .email::<OrderShipped>()
        .email::<Broken>()
        .locale("en", "English")
        .locale("vi", "Tiếng Việt")
        .locale("fr", "Français")
}

fn panel(plugin: EmailTexts<Editor>) -> Panel<Editor> {
    Panel::new(any_user::<Editor>).renderer::<React>().plugin_with(plugin)
}

fn create() -> Application {
    application(panel(emails()))
}

fn create_with_teams() -> Application {
    application(
        Panel::new(any_user::<Editor>)
            .renderer::<React>()
            .tenant::<Team>()
            .plugin_with(emails().tenant_texts()),
    )
}

fn create_with_content_locales() -> Application {
    application(
        panel(EmailTexts::default().email::<OrderShipped>())
            .content_locale("en", "English")
            .content_locale("fr", "French"),
    )
}

fn application(panel: Panel<Editor>) -> Application {
    let app = plugin_app(env!("CARGO_MANIFEST_DIR"), panel).with_migrations(fixtures());
    match std::env::var("DATABASE_URL") {
        Ok(url) => app.with_env("DATABASE_URL", url),
        Err(_) => app,
    }
    .create()
}

const TEXT: &str = "/admin/email-texts/order-shipped/en";

const BUTTON: &str = r#"<span data-type="mergeTag" data-id="track_button">{{ track_button }}</span>"#;

fn body(words: &str) -> String {
    format!("<p>{words}</p><p>{BUTTON}</p>")
}

async fn save(app: &Application, url: &str, version: &str, subject: &str, body: &str) -> TestResponse {
    app.patch(url)
        .header("if-match", version)
        .json(json!({ "subject": subject, "body": body }))
        .acting_as(&ADA)
        .await
}

/// The version of the text that `url`'s edit page shows.
async fn version(app: &Application, url: &str) -> String {
    let page = app.get(format!("{url}/edit")).acting_as(&ADA).await;
    let version = page.assert_ok().assert_halogen().prop("record.$version").cloned();
    version
        .as_ref()
        .and_then(Value::as_str)
        .expect("the text's version")
        .to_owned()
}

async fn reset(app: &Application, user: &Editor) -> TestResponse {
    let name = <ResetText<Editor> as ActionName>::NAME;
    app.post(format!("{TEXT}/actions/{name}"))
        .header("if-match", "*")
        .json(json!({}))
        .acting_as(user)
        .await
}

/// The email that goes out in `locale`.
fn sent(text: Text<OrderShipped>, locale: &str) -> laravel::Result<Email> {
    lang::set_locale(locale);
    let email = mail::render(OrderShipped {
        customer: "Ada & <Co>".into(),
        text,
    });
    lang::set_locale("en");
    email
}

/// The application's texts as the next request reads them, since each request reads the cache once.
async fn load(app: &Application) -> laravel::Result<Text<OrderShipped>> {
    app.scope(Text::load).await
}

async fn subjects(app: &Application, locales: &[&str]) -> laravel::Result<Vec<String>> {
    let text = load(app).await?;
    locales
        .iter()
        .map(|locale| Ok(sent(text.clone(), locale)?.subject().to_owned()))
        .collect()
}

/// A text as an older release of the application left it.
async fn leave(locale: &str, subject: &str, body: &str) -> laravel::Result<()> {
    let now = laravel::now().timestamp();
    db::table("halogen_email_texts")
        .insert(values! {
            email: "order-shipped",
            tenant: "",
            locale: locale.to_owned(),
            subject: subject.to_owned(),
            body: body.to_owned(),
            revision: 1,
            created_at: now,
            updated_at: now,
        })
        .await?;
    cache::forget("halogen-email-texts:").await?;
    Ok(())
}

#[test]
fn the_plugin_conforms() {
    assert_plugin_conforms::<Editor, React>(emails());
    assert_plugin_conforms::<Editor, React>(EmailTexts::<Editor>::default());
}

#[test]
fn the_element_gets_the_props_that_it_reads() {
    assert_custom_props(
        &panel(emails()),
        "EmailTextsPreview",
        include_str!("../resources/js/halogen/email-texts-preview.schema.json"),
    );
}

#[laravel::test(app = create)]
async fn the_codes_text_goes_out_until_the_team_changes_it(app: Application) -> laravel::Result<()> {
    let email = sent(load(&app).await?, "en")?;
    assert_eq!(email.subject(), "Order #7 is on its way");
    let html = email.html().expect("the email's HTML");
    assert!(html.contains("Hi Ada &amp; &lt;Co&gt;,"), "{html}");
    assert!(html.contains("track?a=1&amp;b=2"), "{html}");
    assert!(!html.contains("<p></p>") && !html.contains("mergeTag"), "{html}");
    assert!(email.text().is_some_and(|text| text.contains("Hi Ada & <Co>,")));

    save(
        &app,
        TEXT,
        "*",
        "Off it goes: {{ customer_name }}",
        &body("On its way."),
    )
    .await
    .assert_redirect();
    let email = sent(load(&app).await?, "en")?;
    assert_eq!(email.subject(), "Off it goes: Ada & <Co>");
    assert!(email.html().is_some_and(|html| html.contains("On its way.")));
    assert_eq!(subjects(&app, &["vi"]).await?, ["Đơn #7 đã đi"]);
    Ok(())
}

#[laravel::test(app = create)]
async fn a_language_without_a_text_reads_its_parents_then_the_fallbacks_where_the_code_has_none(
    app: Application,
) -> laravel::Result<()> {
    leave("en", "English", &body("English")).await?;
    // The code speaks Vietnamese and no French, so a French reader gets the team's English.
    assert_eq!(
        subjects(&app, &["en-GB", "fr", "vi"]).await?,
        ["English", "English", "Đơn #7 đã đi"]
    );
    leave("vi", "Tiếng Việt", &body("Tiếng Việt")).await?;
    assert_eq!(subjects(&app, &["vi_VN", "vi"]).await?, ["Tiếng Việt", "Tiếng Việt"]);
    Ok(())
}

#[laravel::test(app = create)]
async fn a_language_without_a_text_shows_the_one_that_goes_out(app: Application) -> laravel::Result<()> {
    leave("en", "The team's", &body("The team's")).await?;
    let sent = subjects(&app, &["fr", "vi"]).await?;
    assert_eq!(sent, ["The team's", "Đơn #7 đã đi"]);

    app.get("/admin/email-texts/order-shipped")
        .acting_as(&BAO)
        .await
        .assert_ok()
        .assert_halogen()
        .equals("records.data.1.subject", "Đơn {{ order_number }} đã đi")
        .equals("records.data.2.subject", "The team's")
        .equals("records.data.2.state", "default");
    app.get("/admin/email-texts/order-shipped/fr/edit")
        .acting_as(&ADA)
        .await
        .assert_ok()
        .assert_halogen()
        .equals("record.subject", "The team's")
        .equals("record.preview.subject", "The team's")
        .equals("record.default_subject", "The team's");
    Ok(())
}

#[laravel::test(app = create_with_content_locales)]
async fn the_languages_are_the_panels_content_locales(app: Application) -> laravel::Result<()> {
    app.get("/admin/email-texts/order-shipped")
        .acting_as(&BAO)
        .await
        .assert_ok()
        .assert_halogen()
        .has_count("records.data", 2)
        .equals("records.data.1.locale", "fr")
        .equals("records.data.1.language", "French");
    Ok(())
}

#[laravel::test(app = create)]
async fn a_text_whose_tag_is_gone_is_marked_and_the_default_goes_out(app: Application) -> laravel::Result<()> {
    leave("en", "Hi {{ nickname }}", &body("Hi")).await?;
    leave("vi", "Chào", "<p>Chào</p>").await?;
    assert_eq!(
        subjects(&app, &["en", "vi"]).await?,
        ["Order #7 is on its way", "Đơn #7 đã đi"]
    );

    let list = app
        .get("/admin/email-texts/order-shipped")
        .acting_as(&BAO)
        .await
        .assert_ok()
        .assert_halogen();
    list.equals("records.data.0.language", "English")
        .equals("records.data.0.state", "needs_attention")
        .equals("records.data.1.state", "needs_attention");
    let page = app.get(format!("{TEXT}/edit")).acting_as(&ADA).await;
    page.assert_ok().assert_halogen().equals(
        "heading.subheading",
        "This text isn't sent, because the email has no {{ nickname }} any more. The default goes out.",
    );
    Ok(())
}

#[laravel::test(app = create)]
async fn a_save_refuses_a_tag_that_the_email_hasnt_and_keeps_the_ones_it_needs(
    app: Application,
) -> laravel::Result<()> {
    save(&app, TEXT, "*", "Hi {{ nickname }}", &body("Hi"))
        .await
        .assert_invalid(&["subject"]);
    // A subject is text, so it takes no tag of HTML.
    save(&app, TEXT, "*", "{{ track_button }}", &body("Hi"))
        .await
        .assert_invalid(&["subject"]);
    save(&app, TEXT, "*", "Hi", "<p>Hi</p>").await.assert_invalid(&["body"]);
    assert_eq!(db::table("halogen_email_texts").count().await?, 0);
    Ok(())
}

#[laravel::test(app = create)]
async fn a_save_over_an_older_version_writes_nothing(app: Application) -> laravel::Result<()> {
    let opened = version(&app, TEXT).await;
    save(&app, TEXT, &opened, "First", &body("First"))
        .await
        .assert_redirect();
    save(&app, TEXT, &opened, "Late", &body("Late")).await;
    assert_eq!(subjects(&app, &["en"]).await?, ["First"]);
    let opened = version(&app, TEXT).await;
    save(&app, TEXT, &opened, "Second", &body("Second"))
        .await
        .assert_redirect();
    assert_eq!(subjects(&app, &["en"]).await?, ["Second"]);
    Ok(())
}

#[laravel::test(app = create)]
async fn a_save_from_before_a_reset_writes_nothing_over_the_text_after_it(app: Application) -> laravel::Result<()> {
    save(&app, TEXT, "*", "Before", &body("Before")).await.assert_redirect();
    let opened = version(&app, TEXT).await;
    reset(&app, &ADA).await;
    save(&app, TEXT, "*", "After", &body("After")).await.assert_redirect();
    save(&app, TEXT, &opened, "Late", &body("Late")).await;
    assert_eq!(subjects(&app, &["en"]).await?, ["After"]);
    Ok(())
}

#[laravel::test(app = create)]
async fn the_preview_draws_the_sample_around_the_draft(app: Application) -> laravel::Result<()> {
    let page = app.get(TEXT).acting_as(&BAO).await.assert_ok().assert_halogen();
    let preview = page.prop("record.preview").expect("the preview").clone();
    assert_eq!(preview["values"]["customer_name"], json!({ "text": "Sample" }));
    assert!(
        preview["values"]["track_button"]["html"]
            .as_str()
            .is_some_and(|html| html.contains("track?a=1&amp;b=2")),
        "{preview}"
    );
    assert!(
        preview["frame"]
            .as_str()
            .is_some_and(|frame| frame.matches("<!--halogen-email-body-->").count() == 1),
        "{preview}"
    );
    assert_eq!(preview["subject"], "Order {{ order_number }} is on its way");

    let broken = app
        .get("/admin/email-texts/broken/en")
        .acting_as(&BAO)
        .await
        .assert_ok()
        .assert_halogen();
    broken.equals("record.preview.frame", json!(null));
    Ok(())
}

#[laravel::test(app = create)]
async fn a_test_sends_the_saved_text_over_the_samples_values(app: Application) -> laravel::Result<()> {
    save(&app, TEXT, "*", "Hi {{ customer_name }}", &body("Hi"))
        .await
        .assert_redirect();
    let outbox = mail::fake();
    let test = format!("{TEXT}/actions/{}", <SendTest<Editor> as ActionName>::NAME);
    for (user, address) in [(&BAO, "bao@example.com"), (&ADA, "ada@example.com")] {
        let sent = app
            .post(&test)
            .header("if-match", "*")
            .json(json!({ "address": address }))
            .acting_as(user)
            .await;
        if user.id == BAO.id {
            sent.assert_forbidden();
        }
    }
    outbox
        .assert_sent_times::<OrderShipped>(1)
        .assert_sent_where::<OrderShipped>(|email| {
            email.subject() == "[Test] Hi Sample" && email.to().iter().any(|to| to.email() == "ada@example.com")
        });
    Ok(())
}

#[laravel::test(app = create)]
async fn a_test_that_fails_points_to_the_log(app: Application) -> laravel::Result<()> {
    let name = <SendTest<Editor> as ActionName>::NAME;
    app.post(format!("/admin/email-texts/broken/en/actions/{name}"))
        .header("if-match", "*")
        .json(json!({ "address": "ada@example.com" }))
        .acting_as(&ADA)
        .from("/admin/email-texts/broken/en")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notification(
            Notification::new("The test can't be sent.")
                .body("The application's log says why.")
                .status(Status::Danger),
        );
    Ok(())
}

#[laravel::test(app = create)]
async fn a_reset_takes_the_text_away(app: Application) -> laravel::Result<()> {
    save(&app, TEXT, "*", "Ours", &body("Ours")).await.assert_redirect();
    reset(&app, &BAO).await.assert_forbidden();
    assert_eq!(subjects(&app, &["en"]).await?, ["Ours"]);
    reset(&app, &ADA).await;
    assert_eq!(subjects(&app, &["en"]).await?, ["Order #7 is on its way"]);
    Ok(())
}

#[laravel::test(app = create)]
async fn those_who_only_read_change_nothing_and_others_see_nothing(app: Application) -> laravel::Result<()> {
    app.get(TEXT).acting_as(&CHI).await.assert_forbidden();
    app.get(format!("{TEXT}/edit")).acting_as(&BAO).await.assert_forbidden();
    app.get("/admin/email-texts/order-shipped/de")
        .acting_as(&ADA)
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test(app = create_with_teams)]
async fn each_tenant_has_texts_of_its_own_over_the_applications(app: Application) -> laravel::Result<()> {
    for (id, name, slug) in [(1, "The Forge", "forge"), (2, "The Anvil", "anvil")] {
        db::table("teams")
            .insert(values! { id: id, name: name, slug: slug })
            .await?;
    }
    leave("en", "Everyone's", &body("Everyone's")).await?;
    let url = "/admin/forge/email-texts/order-shipped/en";
    app.get(url)
        .acting_as(&ADA)
        .await
        .assert_ok()
        .assert_halogen()
        .equals("record.state", "default");
    app.get(format!("{url}/edit"))
        .acting_as(&ADA)
        .await
        .assert_ok()
        .assert_halogen()
        .equals("record.subject", "Everyone's");
    save(&app, url, "*", "The Forge's", &body("The Forge's"))
        .await
        .assert_redirect();

    let subject = async |key: i64| -> laravel::Result<String> {
        Ok(sent(Text::load_tenant(key).await?, "en")?.subject().to_owned())
    };
    assert_eq!(subject(1).await?, "The Forge's");
    assert_eq!(subject(2).await?, "Everyone's");
    assert_eq!(subjects(&app, &["en"]).await?, ["Everyone's"]);
    let tenants: Vec<String> = db::table("halogen_email_texts")
        .filter(col("subject").eq("The Forge's"))
        .pluck("tenant")
        .await?;
    assert_eq!(tenants, ["1"]);
    Ok(())
}

#[test]
fn the_words_are_in_vietnamese() {
    let words: BTreeMap<String, Value> = serde_json::from_str(include_str!("../lang/vi.json")).unwrap();
    let sources = [
        include_str!("../src/actions.rs"),
        include_str!("../src/faults.rs"),
        include_str!("../src/lib.rs"),
        include_str!("../src/policy.rs"),
        include_str!("../src/preview.rs"),
        include_str!("../src/resource.rs"),
        include_str!("../src/state.rs"),
        include_str!("../src/text.rs"),
        include_str!("../src/texts.rs"),
    ]
    .concat();
    for word in words.keys() {
        assert!(sources.contains(&format!("\"{word}\"")), "no page says {word:?}");
    }
}
