use laravel::db::{Json, seeder};
use laravel::model::{IntoRow, create, row};
use laravel::time::ToSpan;

use serde_json::json;

use super::staff::member;
use super::{at, message_id};
use crate::models::{
    DiscussionMessage, EDITIONS, HeadingBlock, Issue, IssueSection, IssueStatus, Setting, SponsorBlock, StoryBlock,
    Subscriber, SubscriberStatus,
};

const FIRST_NAMES: [&str; 20] = [
    "Anh", "Binh", "Chau", "Dao", "Giang", "Hieu", "Huong", "Khanh", "Linh", "Long", "Mai", "Nam", "Nhung", "Phuc",
    "Quynh", "Tam", "Thao", "Trang", "Viet", "Yen",
];

const LAST_NAMES: [&str; 25] = [
    "Nguyen", "Tran", "Le", "Pham", "Hoang", "Huynh", "Phan", "Vu", "Vo", "Dang", "Bui", "Do", "Ho", "Ngo", "Duong",
    "Ly", "Tan", "Lim", "Wong", "Singh", "Kumar", "Silva", "Garcia", "Muller", "Smith",
];

/// The issues: subject, preheader and the editor's note.
const ISSUES: [(&str, &str, &str); 6] = [
    (
        "Rust 1.92 lands",
        "Plus: a year of Rust in production",
        "The release we've been waiting for is here.",
    ),
    (
        "Faster queries, fewer indexes",
        "Our PostgreSQL workshop, written up",
        "Bring a slow query to our next workshop.",
    ),
    (
        "Forms everyone can fill in",
        "Accessible React, step by step",
        "Accessibility is a feature. Here's how to ship it.",
    ),
    (
        "Admin panels, type-safe",
        "Watch the stream again",
        "Thanks to everyone who joined us online.",
    ),
    (
        "WebAssembly beyond the browser",
        "Next week in Hanoi",
        "Our next meetup is about the server side of WebAssembly.",
    ),
    (
        "The year in review",
        "Our best stories of the year",
        "A draft of the year's last issue.",
    ),
];

/// The audience desk: 500 subscribers across statuses, editions and languages, six issues of the
/// newsletter (four sent, one scheduled, one draft), the editors' thread on the scheduled one, and
/// the publication's settings.
#[seeder]
pub async fn audience() -> laravel::Result<()> {
    let subscribers = (0..500).map(subscriber).collect::<laravel::Result<Vec<_>>>()?;
    Subscriber::insert(subscribers).await?;

    let mut next = None;
    for (number, (subject, preheader, intro)) in (1..).zip(ISSUES) {
        let status = match number {
            1..=4 => IssueStatus::Sent,
            5 => IssueStatus::Scheduled,
            _ => IssueStatus::Draft,
        };
        let (sent, written) = match status {
            IssueStatus::Sent => (
                Some(at(-28 * (5 - i64::from(number)), 1, 0)?),
                -28 * (5 - i64::from(number)) - 3,
            ),
            _ => (None, -i64::from(7 - number)),
        };
        // Each note greets its reader by name.
        let intro = format!(
            r#"<p>Hi <span data-type="mergeTag" data-id="first_name">{{{{ First name }}}}</span>,</p><p>{intro}</p>"#
        );
        let issue = create!(Issue {
            number,
            subject,
            preheader,
            intro,
            sections: Json(sections(subject)),
            track_opens: number != 3,
            status,
            send_at: (status == IssueStatus::Scheduled).then(|| at(3, 1, 0)).transpose()?,
            sent_at: sent,
            created_at: at(written, 1, 0)?,
        })
        .await?;
        if status == IssueStatus::Scheduled {
            next = Some(issue);
        }
    }
    if let Some(issue) = next {
        planning_thread(&issue).await?;
    }

    create!(Setting {
        site_name: "The Forge",
        tagline: "Software, written well.",
        contact_email: "newsroom@example.com",
        comments_enabled_by_default: true,
        structured_data: r#"{"@context":"https://schema.org","@type":"NewsMediaOrganization","name":"The Forge","url":"https://theforge.example"}"#,
    })
    .await?;

    Ok(())
}

/// The editors' thread on the next issue, which leads with the Hanoi meetup.
async fn planning_thread(issue: &Issue) -> laravel::Result<()> {
    let (admin, editor) = (member("test@example.com").await?, member("editor@example.com").await?);
    let asked = at(-2, 2, 0)?;
    let lead = create!(DiscussionMessage {
        id: message_id(asked),
        user_id: Some(admin.id),
        panel: "/admin",
        context_type: "issues",
        context_key: issue.id.to_string(),
        body: "The Hanoi meetup is confirmed. @Minh Nguyen, can we lead with its WebAssembly story?",
        mentions: Json(vec![json!(editor.id)]),
        created_at: asked,
    })
    .await?;
    let answered = at(-2, 4, 0)?;
    create!(DiscussionMessage {
        id: message_id(answered),
        user_id: Some(editor.id),
        panel: "/admin",
        context_type: "issues",
        context_key: issue.id.to_string(),
        parent_id: Some(lead.id),
        body: "Yes. I'll move the sponsor below it and keep the year in review for the last issue.",
        mentions: Json(Vec::new()),
        created_at: answered,
    })
    .await?;
    Ok(())
}

/// The `index`th subscriber: most are subscribed, the rest pending, unsubscribed or bounced, and
/// they joined over the last year, the newest last.
fn subscriber(index: usize) -> laravel::Result<impl IntoRow<Subscriber>> {
    let (first, last) = (FIRST_NAMES[index % 20], LAST_NAMES[index / 20]);
    let status = match index % 10 {
        1 => SubscriberStatus::Unsubscribed,
        3 => SubscriberStatus::Pending,
        7 if index % 4 == 3 => SubscriberStatus::Bounced,
        _ => SubscriberStatus::Subscribed,
    };
    let editions = (index % 15) + 1;
    let interests = EDITIONS
        .iter()
        .enumerate()
        .filter(|(bit, _)| editions & (1 << bit) != 0)
        .map(|(_, (key, _))| key.to_string())
        .collect::<Vec<_>>();
    let joined = at(
        -365 + (index as i64 * 365) / 500,
        (index % 14) as i8 + 1,
        (index % 60) as i8,
    )?;
    Ok(row!(Subscriber {
        email: format!("{}.{}@example.net", first.to_lowercase(), last.to_lowercase()),
        first_name: first,
        last_name: (!index.is_multiple_of(17)).then_some(last),
        status,
        interests: Json(interests),
        locale: if index.is_multiple_of(3) { "en" } else { "vi" },
        source: match index % 7 {
            0 => "import",
            1 => "panel",
            _ => "website",
        },
        confirmed_at: (status != SubscriberStatus::Pending).then(|| joined + 2.hours()),
        created_at: joined,
    }))
}

/// An issue's blocks: a heading, two stories and a sponsor.
fn sections(subject: &str) -> Vec<IssueSection> {
    vec![
        IssueSection::Heading(HeadingBlock {
            content: subject.to_owned(),
        }),
        IssueSection::Story(StoryBlock {
            post_id: None,
            title: format!("{subject}: the full story"),
            summary: "The week's lead story, from the magazine.".to_owned(),
            url: "https://theforge.example/posts".to_owned(),
        }),
        IssueSection::Story(StoryBlock {
            post_id: None,
            title: "From the community".to_owned(),
            summary: "What readers built, asked and shared.".to_owned(),
            url: "https://theforge.example/community".to_owned(),
        }),
        IssueSection::Sponsor(SponsorBlock {
            name: "Anvil Cloud".to_owned(),
            url: "https://anvil.example".to_owned(),
            blurb: "Hosting for teams who ship on Fridays.".to_owned(),
            logo: None,
        }),
    ]
}
