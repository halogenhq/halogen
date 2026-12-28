use halogen_settings::Group;
use laravel::db::{Json, seeder};
use laravel::model::{IntoRow, Morph, create, row};
use laravel::time::{Timestamp, ToSpan};

use serde_json::{Map, Value, json};

use super::publications::title;
use super::staff::member;
use super::{at, ulid_at};
use crate::admin::pages::Settings;
use crate::models::{
    Delivery, DiscussionMessage, EDITIONS, HeadingBlock, Issue, IssueSection, IssueStatus, Leadable, Meetup, Post,
    Publication, SponsorBlock, StoryBlock, Subscriber, SubscriberStatus,
};

const FIRST_NAMES: [&str; 20] = [
    "Anh", "Binh", "Chau", "Dao", "Giang", "Hieu", "Huong", "Khanh", "Linh", "Long", "Mai", "Nam", "Nhung", "Phuc",
    "Quynh", "Tam", "Thao", "Trang", "Viet", "Yen",
];

const LAST_NAMES: [&str; 25] = [
    "Nguyen", "Tran", "Le", "Pham", "Hoang", "Huynh", "Phan", "Vu", "Vo", "Dang", "Bui", "Do", "Ho", "Ngo", "Duong",
    "Ly", "Tan", "Lim", "Wong", "Singh", "Kumar", "Silva", "Garcia", "Muller", "Smith",
];

/// The title of the post or of the meetup that an issue leads with.
enum LeadsWith {
    Post(&'static str),
    Meetup(&'static str),
}

/// An issue: its subject, its preheader in English and in Vietnamese, the editor's note and what it
/// leads with. A draft's preheader waits for its Vietnamese.
type SeededIssue = (
    &'static str,
    &'static str,
    Option<&'static str>,
    &'static str,
    Option<LeadsWith>,
);

const ISSUES: [SeededIssue; 6] = [
    (
        "Rust 1.92 lands",
        "Plus: a year of Rust in production",
        Some("Thêm: một năm chạy Rust trong sản xuất"),
        "The release we've been waiting for is here.",
        Some(LeadsWith::Post("Rust 1.92: what changed")),
    ),
    (
        "Faster queries, fewer indexes",
        "Our PostgreSQL workshop, written up",
        Some("Ghi chép buổi workshop PostgreSQL của chúng tôi"),
        "Bring a slow query to our next workshop.",
        Some(LeadsWith::Meetup("Hands-on PostgreSQL tuning")),
    ),
    (
        "Forms everyone can fill in",
        "Accessible React, step by step",
        Some("React dễ tiếp cận, từng bước một"),
        "Accessibility is a feature. Here's how to ship it.",
        Some(LeadsWith::Post("A field guide to accessible forms")),
    ),
    (
        "Admin panels, type-safe",
        "Watch the stream again",
        Some("Xem lại buổi phát trực tiếp"),
        "Thanks to everyone who joined us online.",
        Some(LeadsWith::Meetup("Type-safe admin panels")),
    ),
    (
        "WebAssembly beyond the browser",
        "Next week in Hanoi",
        Some("Tuần sau tại Hà Nội"),
        "Our next meetup is about the server side of WebAssembly.",
        Some(LeadsWith::Meetup("WebAssembly beyond the browser")),
    ),
    (
        "The year in review",
        "Our best stories of the year",
        None,
        "A draft of the year's last issue.",
        None,
    ),
];

/// What the newsletter's provider reported of The Forge's first three issues: the addresses that took each, the readers
/// who opened it and the addresses that refused it. The third tracks no opens, and the fourth waits for its report.
const DELIVERIES: [(i32, i32, i32); 3] = [(482, 213, 6), (488, 197, 4), (491, 0, 3)];

/// The readers whom each of The Forge's sent issues went to, whose addresses took the email or refused it.
const READERS: [i32; 4] = [488, 492, 494, 495];

/// The Anvil's readers when its first issue went out.
const ANVIL_READERS: i32 = 45;

/// The Anvil's issues, numbered from 1 as The Forge's are, with the same parts.
const ANVIL_ISSUES: [SeededIssue; 2] = [
    (
        "Rust on the ESP32",
        "Plus: six RISC-V boards on our bench",
        Some("Thêm: sáu bo mạch RISC-V trên bàn thử của chúng tôi"),
        "Our first issue, for everyone who builds the hardware and the code on it.",
        Some(LeadsWith::Post("Rust on the ESP32-C6, a field guide")),
    ),
    (
        "Firmware that updates itself",
        "Over the air, and back again",
        None,
        "A draft of our second issue.",
        None,
    ),
];

// A preheader in each language that the newsletter's readers take it in.
fn preheader(english: &str, vietnamese: Option<&str>) -> Option<Json<Value>> {
    let mut lines = Map::from_iter([("en".to_owned(), Value::from(english))]);
    lines.extend(vietnamese.map(|line| ("vi".to_owned(), Value::from(line))));
    Some(Json(Value::Object(lines)))
}

/// The audience desk: The Forge's 500 subscribers across statuses, editions and languages, the first of
/// them from its launch year, six issues of its newsletter (four sent, one scheduled, one draft) with the
/// deliveries of the first three, the editors' thread on the scheduled one, and the publication's settings;
/// then The Anvil's 60 readers, whose addresses also read The Forge, and its two issues, one sent and one draft.
#[seeder]
pub async fn audience() -> laravel::Result<()> {
    super::publications().await?;
    let (forge, anvil) = (title("forge").await?, title("anvil").await?);

    let sign_ups = sign_ups();
    let subscribers = (0..500)
        .map(|index| subscriber(&forge, index, forge_joined(index, &sign_ups)?))
        .collect::<laravel::Result<Vec<_>>>()?;
    Subscriber::insert(subscribers).await?;

    let mut next = None;
    for (number, (subject, english, vietnamese, intro, leads_with)) in (1..).zip(ISSUES) {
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
        let lead = lead(&forge, leads_with).await?;
        let readers = READERS.get(usize::try_from(number - 1)?).copied();
        let issue = create!(Issue {
            publication_id: forge.id,
            number,
            subject,
            preheader: preheader(english, vietnamese),
            lead_type: lead.as_ref().map(Morph::morph),
            lead_id: lead.as_ref().map(|lead| *lead.key()),
            intro,
            sections: sections(subject),
            track_opens: number != 3,
            status,
            send_at: (status == IssueStatus::Scheduled).then(|| at(3, 1, 0)).transpose()?,
            sent_at: sent,
            readers,
            reached: readers,
            created_at: at(written, 1, 0)?,
        })
        .await?;
        if let Some(&(delivered, opened, bounced)) = DELIVERIES.get(usize::try_from(number - 1)?) {
            create!(Delivery {
                issue_id: issue.id,
                delivered,
                opened,
                bounced,
            })
            .await?;
        }
        if status == IssueStatus::Scheduled {
            next = Some(issue);
        }
    }
    if let Some(issue) = next {
        planning_thread(&issue).await?;
    }

    let readers = (0..60)
        .map(|index| subscriber(&anvil, index, joined(index, &sign_ups)?))
        .collect::<laravel::Result<Vec<_>>>()?;
    Subscriber::insert(readers).await?;
    for (number, (subject, english, vietnamese, intro, leads_with)) in (1..).zip(ANVIL_ISSUES) {
        let sent = number == 1;
        let lead = lead(&anvil, leads_with).await?;
        create!(Issue {
            publication_id: anvil.id,
            number,
            subject,
            preheader: preheader(english, vietnamese),
            lead_type: lead.as_ref().map(Morph::morph),
            lead_id: lead.as_ref().map(|lead| *lead.key()),
            intro: format!("<p>{intro}</p>"),
            sections: sections(subject),
            status: if sent { IssueStatus::Sent } else { IssueStatus::Draft },
            sent_at: sent.then(|| at(-14, 1, 0)).transpose()?,
            readers: sent.then_some(ANVIL_READERS),
            reached: sent.then_some(ANVIL_READERS),
            created_at: at(if sent { -17 } else { -1 }, 1, 0)?,
        })
        .await?;
    }

    Settings {
        tagline: Some("Software, written well.".to_owned()),
        structured_data: Some(
            r#"{"@context":"https://schema.org","@type":"NewsMediaOrganization","name":"The Forge","url":"https://theforge.example"}"#
                .to_owned(),
        ),
        ..Settings::default()
    }
    .save()
    .await?;

    Ok(())
}

/// The post of `publication` or the meetup that an issue leads with, if it's seeded.
async fn lead(publication: &Publication, with: Option<LeadsWith>) -> laravel::Result<Option<Leadable>> {
    Ok(match with {
        Some(LeadsWith::Post(title)) => Post::query()
            .filter(Post::publication_id.eq(publication.id))
            .filter(Post::title.eq(title))
            .first()
            .await?
            .map(Leadable::Post),
        Some(LeadsWith::Meetup(title)) => Meetup::query()
            .filter(Meetup::title.eq(title))
            .first()
            .await?
            .map(Leadable::Meetup),
        None => None,
    })
}

/// The editors' thread on the next issue, which leads with the Hanoi meetup.
async fn planning_thread(issue: &Issue) -> laravel::Result<()> {
    let (admin, editor) = (member("test@example.com").await?, member("editor@example.com").await?);
    let asked = at(-2, 2, 0)?;
    let lead = create!(DiscussionMessage {
        id: ulid_at(asked),
        user_id: Some(admin.id),
        panel: "/admin",
        context_type: "issues",
        context_key: issue.id.to_string(),
        body: "The Hanoi meetup is confirmed. @Minh Nguyen, can we lead with its WebAssembly story?",
        mentions: vec![json!(editor.id)],
        created_at: asked,
    })
    .await?;
    let answered = at(-2, 4, 0)?;
    create!(DiscussionMessage {
        id: ulid_at(answered),
        user_id: Some(editor.id),
        panel: "/admin",
        context_type: "issues",
        context_key: issue.id.to_string(),
        parent_id: Some(lead.id),
        body: "Yes. I'll move the sponsor below it and keep the year in review for the last issue.",
        mentions: Vec::new(),
        created_at: answered,
    })
    .await?;
    Ok(())
}

/// How many readers join on a day, by how long ago it was in the 28 days between two issues: most as one
/// goes out and readers pass it on, and some more with a big story.
const SIGN_UPS: [i64; 28] = [
    5, 2, 1, 0, 2, 2, 1, 0, 0, 1, 4, 2, 1, 1, 0, 1, 1, 1, 3, 1, 0, 1, 1, 0, 2, 3, 4, 5,
];

/// How many days ago each of 500 readers joined, the newest first: fewer the longer ago.
fn sign_ups() -> Vec<i64> {
    (1..)
        .flat_map(|day: i64| {
            let readers = (SIGN_UPS[(day % 28) as usize] * (730 - day) + 365) / 730;
            (0..readers).map(move |_| day)
        })
        .take(500)
        .collect()
}

/// When the `index`th reader of a title joined, the newest last.
fn joined(index: usize, sign_ups: &[i64]) -> laravel::Result<Timestamp> {
    at(-sign_ups[499 - index], (index % 14) as i8 + 1, (index % 60) as i8)
}

/// When The Forge's `index`th reader joined. Its first readers subscribed in its launch year, 2024, at
/// the edges of the year in Hanoi, which a year's filter in the panel's zone and one in UTC count
/// apart: 14 as the year began, 14 in its last minute and 7 as 2025 began. The rest joined over the
/// last year.
fn forge_joined(index: usize, sign_ups: &[i64]) -> laravel::Result<Timestamp> {
    let moment = match index {
        0..14 => "2024-01-01T00:00:00+07:00",
        14..28 => "2024-12-31T23:59:00+07:00",
        28..35 => "2025-01-01T00:00:00+07:00",
        _ => return joined(index, sign_ups),
    };
    Ok(moment.parse()?)
}

/// The `index`th subscriber of `publication`, who joined at `joined`: most are subscribed, the rest
/// pending, unsubscribed or bounced.
fn subscriber(publication: &Publication, index: usize, joined: Timestamp) -> laravel::Result<impl IntoRow<Subscriber>> {
    // Past the first 40, whom the HTTP cases find by name, the names come in no order.
    let named = if index < 40 {
        index
    } else {
        40 + (index - 40) * 187 % 460
    };
    let (first, last) = (FIRST_NAMES[named % 20], LAST_NAMES[named / 20]);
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
    Ok(row!(Subscriber {
        publication_id: publication.id,
        email: format!("{}.{}@example.net", first.to_lowercase(), last.to_lowercase()),
        first_name: first,
        last_name: (!index.is_multiple_of(17)).then_some(last),
        status,
        interests,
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
            url: "https://example.com/posts".to_owned(),
        }),
        IssueSection::Story(StoryBlock {
            post_id: None,
            title: "From the community".to_owned(),
            summary: "What readers built, asked and shared.".to_owned(),
            url: "https://example.com/community".to_owned(),
        }),
        IssueSection::Sponsor(SponsorBlock {
            name: "Anvil Cloud".to_owned(),
            url: "https://example.com/anvil-cloud".to_owned(),
            blurb: "Hosting for teams who ship on Fridays.".to_owned(),
            logo: None,
        }),
    ]
}
