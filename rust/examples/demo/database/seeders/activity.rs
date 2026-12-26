use halogen::events::FieldChange;
use laravel::db::Json;
use laravel::model::create;
use laravel::time::{Timestamp, ToSpan};
use serde_json::{Value, json};

use super::publications::title;
use super::staff::member;
use super::{at, ulid_at};
use crate::models::{ActivityEntry, Comment, Issue, Post, Publication, Tag, User, Venue};

const HEADLINE: &str = "Why open source needs funding";
const TEASER: &str = "Maintainers can't live on stars.";
const BLURRED: &str = "hanoi-meetup-blurred.jpg";

/// A record that the staff wrote, with what it holds as its fields' names and values.
struct Record {
    resource: &'static str,
    key: Option<String>,
    title: Option<String>,
    held: Value,
}

impl Record {
    fn new(
        resource: &'static str,
        key: impl ToString,
        title: impl Into<String>,
        held: impl serde::Serialize,
    ) -> laravel::Result<Self> {
        Ok(Self {
            resource,
            key: Some(key.to_string()),
            title: Some(title.into()),
            held: serde_json::to_value(held)?,
        })
    }

    fn post(post: &Post) -> laravel::Result<Self> {
        Self::new("posts", post.id, &post.title, post)
    }

    fn issue(issue: &Issue) -> laravel::Result<Self> {
        Self::new("issues", issue.id, &issue.subject, issue)
    }

    // As the panel names a comment to Minh, who reads it in English.
    fn comment(comment: &Comment, post: &Post) -> laravel::Result<Self> {
        let title = format!("Comment by {} on {}", comment.author_name, post.title);
        Self::new("comments", comment.id, title, comment)
    }

    /// The change of `field` from `old` to what the record holds.
    fn from(&self, field: &str, old: Value) -> FieldChange {
        change(field, old, self.held[field].clone())
    }

    fn first(&self, fields: &[&str]) -> Vec<FieldChange> {
        fields.iter().map(|field| self.from(field, Value::Null)).collect()
    }
}

fn change(field: &str, old: impl Into<Value>, new: impl Into<Value>) -> FieldChange {
    FieldChange {
        field: field.into(),
        label: None,
        old: old.into(),
        new: new.into(),
        ..FieldChange::default()
    }
}

/// The log as it's written. It reads its entries by their keys, so those of one minute are a millisecond apart.
#[derive(Default)]
struct Log {
    place: i64,
}

impl Log {
    async fn write(
        &mut self,
        moment: Timestamp,
        actor: &User,
        tenant: Option<&Publication>,
        event: &str,
        record: Option<&Record>,
        changes: Vec<FieldChange>,
    ) -> laravel::Result<()> {
        self.entry(moment, actor, tenant, event, record, changes, None).await
    }

    #[expect(clippy::too_many_arguments, reason = "an entry's columns")]
    async fn entry(
        &mut self,
        moment: Timestamp,
        actor: &User,
        tenant: Option<&Publication>,
        event: &str,
        record: Option<&Record>,
        changes: Vec<FieldChange>,
        batch: Option<String>,
    ) -> laravel::Result<()> {
        create!(ActivityEntry {
            id: ulid_at(moment + self.place.milliseconds()),
            user_id: Some(actor.id),
            panel: "/admin",
            resource: record.map(|record| record.resource.to_owned()),
            record_key: record.and_then(|record| record.key.clone()),
            record_title: record.and_then(|record| record.title.clone()),
            event: event,
            batch: batch,
            tenant: tenant.map(|publication| publication.id.to_string()),
            changes: Json(changes),
            created_at: moment,
        })
        .await?;
        self.place += 1;
        Ok(())
    }
}

/// The staff's last week, oldest first, as the panel logs it: the newest entry of a field says what its record holds.
pub async fn activity() -> laravel::Result<()> {
    let linh = member("test@example.com").await?;
    let minh = member("editor@example.com").await?;
    let an = member("author@example.com").await?;
    let chi = member("moderator@example.com").await?;
    let forge = title("forge").await?;
    let anvil = title("anvil").await?;
    let testing = post("The case for property-based testing").await?;
    let planning = post("The case for query planning").await?;
    let praise = comments(&testing).await?;
    let spam = comments(&planning).await?;
    let funding = Record::post(&post("The case for open-source funding").await?)?;
    let typescript = Record::post(&post("The case for TypeScript 6").await?)?;
    let query_plan = Record::post(&planning)?;
    let spam = Record::comment(&spam[0], &planning)?;
    let next = Record::issue(&issue(&forge, 5).await?)?;
    let firmware = Record::issue(&issue(&anvil, 2).await?)?;
    let riscv = Tag::query()
        .filter(Tag::publication_id.eq(anvil.id))
        .filter(Tag::name.eq("RISC-V"))
        .first_or_fail()
        .await?;
    let riscv = Record::new("tags", riscv.id, &riscv.name, &riscv)?;
    let loft = Venue::query()
        .filter(Venue::name.eq("The Forge Loft"))
        .first_or_fail()
        .await?;
    let loft = Record::new("venues", loft.id, &loft.name, &loft)?;
    let draft = Record {
        resource: funding.resource,
        key: funding.key.clone(),
        title: Some(HEADLINE.into()),
        held: funding.held.clone(),
    };
    let settings = Record {
        resource: "website/settings",
        key: None,
        title: None,
        held: Value::Null,
    };
    let blurred = Record::new("media", BLURRED, BLURRED, ())?;
    let approved = || vec![change("status", "pending", "approved")];
    let submitted = || vec![change("stage", "draft", "in_review")];
    let (on_forge, on_anvil) = (Some(&forge), Some(&anvil));
    let mut log = Log::default();

    log.write(
        at(-7, 2, 10)?,
        &minh,
        on_forge,
        "approve",
        Some(&Record::comment(&praise[0], &testing)?),
        approved(),
    )
    .await?;
    let selected = at(-7, 8, 30)?;
    for comment in &praise[2..] {
        let comment = Record::comment(comment, &testing)?;
        let batch = Some(ulid_at(selected).to_string());
        log.entry(
            selected,
            &minh,
            on_forge,
            "approve-selected",
            Some(&comment),
            approved(),
            batch,
        )
        .await?;
    }
    log.write(
        at(-6, 2, 40)?,
        &minh,
        on_anvil,
        "updated",
        Some(&riscv),
        vec![riscv.from("handle", json!("risc-v"))],
    )
    .await?;
    let tagline = change(
        "tagline",
        "Software, made by the people who make it.",
        "Software, written well.",
    );
    log.write(
        at(-6, 7, 15)?,
        &linh,
        on_forge,
        "page_saved",
        Some(&settings),
        vec![tagline],
    )
    .await?;
    log.write(
        at(-5, 9, 0)?,
        &minh,
        on_forge,
        "submit-for-review",
        Some(&query_plan),
        submitted(),
    )
    .await?;
    log.write(
        at(-4, 1, 52)?,
        &linh,
        None,
        "logged_in",
        None,
        vec![change("ip", Value::Null, "192.0.2.10")],
    )
    .await?;
    let published = vec![
        query_plan.from("stage", json!("in_review")),
        query_plan.from("published", json!(false)),
        query_plan.from("published_at", Value::Null),
    ];
    log.write(at(-4, 2, 0)?, &linh, on_forge, "publish", Some(&query_plan), published)
        .await?;
    log.write(
        at(-4, 9, 10)?,
        &minh,
        on_forge,
        "mark-as-spam",
        Some(&spam),
        vec![spam.from("status", json!("pending"))],
    )
    .await?;

    let mut created = vec![
        change("title", Value::Null, HEADLINE),
        change("excerpt", Value::Null, TEASER),
    ];
    created.extend(funding.first(&["content", "category_id", "reading_time"]));
    created.push(change("stage", Value::Null, "draft"));
    created.extend(funding.first(&["published", "visibility", "comments_enabled", "featured"]));
    log.write(at(-3, 3, 0)?, &linh, on_forge, "created", Some(&draft), created)
        .await?;
    log.write(
        at(-3, 9, 0)?,
        &linh,
        on_forge,
        "submit-for-review",
        Some(&draft),
        submitted(),
    )
    .await?;
    let edited = vec![
        funding.from("title", json!(HEADLINE)),
        funding.from("excerpt", json!(TEASER)),
        funding.from("reviewer_id", Value::Null),
        funding.from("stage", json!("in_review")),
    ];
    log.write(at(-3, 10, 20)?, &minh, on_forge, "updated", Some(&funding), edited)
        .await?;
    log.write(at(-3, 10, 20)?, &minh, on_forge, "reindexed", Some(&funding), vec![])
        .await?;

    let english = json!({ "en": "Next week in Hanoi" });
    let mut created = next.first(&["number", "subject"]);
    created.push(change("preheader", Value::Null, english.clone()));
    created.extend(next.first(&["lead_type", "lead_id", "intro", "sections", "track_opens"]));
    created.push(change("status", Value::Null, "draft"));
    log.write(at(-2, 1, 0)?, &linh, on_forge, "created", Some(&next), created)
        .await?;
    let scheduled = vec![
        next.from("preheader", english),
        next.from("status", json!("draft")),
        next.from("send_at", Value::Null),
    ];
    log.write(at(-2, 4, 30)?, &minh, on_forge, "updated", Some(&next), scheduled)
        .await?;
    log.write(at(-2, 4, 40)?, &minh, on_forge, "send-test-issue", Some(&next), vec![])
        .await?;
    log.write(
        at(-2, 7, 0)?,
        &minh,
        on_forge,
        "deleted",
        Some(&blurred),
        vec![change("name", BLURRED, Value::Null)],
    )
    .await?;

    let created = firmware.first(&[
        "number",
        "subject",
        "preheader",
        "intro",
        "sections",
        "track_opens",
        "status",
    ]);
    log.write(at(-1, 1, 0)?, &linh, on_anvil, "created", Some(&firmware), created)
        .await?;
    let refitted = vec![
        loft.from("capacity", json!(60)),
        loft.from("amenities", json!(["wifi", "projector"])),
    ];
    log.write(at(-1, 2, 30)?, &chi, on_forge, "updated", Some(&loft), refitted)
        .await?;
    let teaser = typescript.from("excerpt", json!("What TypeScript 6 brings, and what it breaks."));
    log.write(at(-1, 4, 0)?, &an, on_forge, "updated", Some(&typescript), vec![teaser])
        .await?;
    log.write(at(-1, 4, 0)?, &an, on_forge, "reindexed", Some(&typescript), vec![])
        .await?;
    log.write(at(-1, 10, 31)?, &chi, None, "logged_out", None, vec![]).await
}

async fn post(title: &str) -> laravel::Result<Post> {
    Post::query().filter(Post::title.eq(title)).first_or_fail().await
}

async fn issue(publication: &Publication, number: i32) -> laravel::Result<Issue> {
    Issue::query()
        .filter(Issue::publication_id.eq(publication.id))
        .filter(Issue::number.eq(number))
        .first_or_fail()
        .await
}

async fn comments(post: &Post) -> laravel::Result<Vec<Comment>> {
    let comments = Comment::query()
        .filter(Comment::post_id.eq(post.id))
        .order_by(Comment::id.asc())
        .get()
        .await?;
    Ok(comments.into_iter().collect())
}
