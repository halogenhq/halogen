use std::collections::BTreeMap;

use halogen_media_library::spatie_medialibrary::{MediaLibrary, ModelRef};
use halogen_tags::spatie_tags::{self, HasTags};
use laravel::db::{self, seeder, values};
use laravel::model::{Model, create};
use laravel::storage;
use laravel::time::Timestamp;
use laravel::time::{ToSpan, civil};
use serde_json::{Map, Value, json};

use super::at;
use super::staff::member;
use crate::admin::room_return::STATEMENT;
use crate::models::{AgendaItem, Amenity, Audience, Level, Meetup, MeetupKind, Post, Speaker, Venue};

struct Place {
    name: &'static str,
    address: &'static str,
    city: &'static str,
    country_code: &'static str,
    postal_code: &'static str,
    phone: &'static str,
    capacity: i32,
    amenities: &'static [Amenity],
    details: &'static [(&'static str, &'static str)],
    photos: [(&'static str, &'static [u8]); 2],
    latitude: f64,
    longitude: f64,
}

const VENUES: [Place; 4] = [
    Place {
        name: "The Forge Loft",
        address: "12 Hang Bai, Hoan Kiem",
        city: "Hanoi",
        country_code: "VN",
        postal_code: "100000",
        phone: "+842438260100",
        capacity: 80,
        amenities: &[Amenity::Wifi, Amenity::Projector, Amenity::StepFreeAccess],
        details: &[("Door code", "2468#"), ("Wi-Fi", "Forge-Guest"), ("Contact", "Chi Vo")],
        photos: [
            (
                "venues/hanoi-1.jpg",
                include_bytes!("../../../../../examples/forge/media/venues/hanoi-1.jpg"),
            ),
            (
                "venues/hanoi-2.jpg",
                include_bytes!("../../../../../examples/forge/media/venues/hanoi-2.jpg"),
            ),
        ],
        latitude: 21.0245,
        longitude: 105.8532,
    },
    Place {
        name: "Saigon Assembly Hall",
        address: "45 Le Loi, District 1",
        city: "Ho Chi Minh City",
        country_code: "VN",
        postal_code: "700000",
        phone: "+842838220200",
        capacity: 150,
        amenities: &[
            Amenity::Wifi,
            Amenity::Projector,
            Amenity::Parking,
            Amenity::StepFreeAccess,
        ],
        details: &[("Contact", "Front desk, ground floor"), ("Wi-Fi", "Assembly-Events")],
        photos: [
            (
                "venues/saigon-1.jpg",
                include_bytes!("../../../../../examples/forge/media/venues/saigon-1.jpg"),
            ),
            (
                "venues/saigon-2.jpg",
                include_bytes!("../../../../../examples/forge/media/venues/saigon-2.jpg"),
            ),
        ],
        latitude: 10.7731,
        longitude: 106.7009,
    },
    Place {
        name: "Han River Studio",
        address: "88 Bach Dang, Hai Chau",
        city: "Da Nang",
        country_code: "VN",
        postal_code: "550000",
        phone: "+842363820300",
        capacity: 40,
        amenities: &[Amenity::Wifi, Amenity::Parking],
        details: &[("Door code", "1357"), ("Wi-Fi", "HanRiver")],
        photos: [
            (
                "venues/da-nang-1.jpg",
                include_bytes!("../../../../../examples/forge/media/venues/da-nang-1.jpg"),
            ),
            (
                "venues/da-nang-2.jpg",
                include_bytes!("../../../../../examples/forge/media/venues/da-nang-2.jpg"),
            ),
        ],
        latitude: 16.0678,
        longitude: 108.2244,
    },
    Place {
        name: "Marina Commons",
        address: "1 Straits View",
        city: "Singapore",
        country_code: "SG",
        postal_code: "018989",
        phone: "+6568000400",
        capacity: 120,
        amenities: &[Amenity::Wifi, Amenity::Projector, Amenity::StepFreeAccess],
        details: &[("Contact", "Level 3 reception"), ("Wi-Fi", "Commons-Guest")],
        photos: [
            (
                "venues/singapore-1.jpg",
                include_bytes!("../../../../../examples/forge/media/venues/singapore-1.jpg"),
            ),
            (
                "venues/singapore-2.jpg",
                include_bytes!("../../../../../examples/forge/media/venues/singapore-2.jpg"),
            ),
        ],
        latitude: 1.2789,
        longitude: 103.8536,
    },
];

/// A speaker: name, talk, minutes, and the email and GitHub handle of a keynote speaker.
type SpeakerRow = (
    &'static str,
    &'static str,
    i32,
    Option<&'static str>,
    Option<&'static str>,
);

struct Event {
    title: &'static str,
    kind: MeetupKind,
    level: Level,
    /// The venue's index in `VENUES`, or none for an online meetup.
    venue: Option<usize>,
    /// Days from the run's date: five meetups are past, three upcoming.
    days: i64,
    capacity: Option<i32>,
    reserved_seats: i32,
    price: Option<i64>,
    /// The topics by their English names, whose hashtags are their names in lower case.
    topics: &'static [&'static str],
    keywords: Option<&'static str>,
    languages: &'static [&'static str],
    audiences: &'static [Audience],
    blurb: &'static str,
    speakers: &'static [SpeakerRow],
    /// The slots: title, start in Hanoi time and minutes.
    agenda: &'static [(&'static str, (i8, i8), i32)],
}

const SLIDES: (&str, &[u8]) = (
    "slides/shipping-rust.pdf",
    include_bytes!("../../../../../examples/forge/media/slides/shipping-rust.pdf"),
);

/// The name that the first meetup's deck had on its speaker's computer.
const SLIDES_NAME: &str = "Shipping Rust - Rust in production.pdf";

/// A photo of a meetup. Nobody has described the one of the night itself yet.
struct Photo {
    name: &'static str,
    file: &'static str,
    bytes: &'static [u8],
    alternative_text: Option<&'static str>,
    credit: Option<&'static str>,
}

/// The community team's photos of the first two meetups, by the meetup's index in `MEETUPS`, in their order.
const PHOTOS: [(usize, &[Photo]); 2] = [
    (
        0,
        &[
            Photo {
                name: "Lan Phan on stage",
                file: "stage.jpg",
                bytes: include_bytes!("../../../../../examples/forge/media/meetups/stage.jpg"),
                alternative_text: Some("Lan Phan speaks beside a screen of slides"),
                credit: Some("Chi Vo"),
            },
            Photo {
                name: "A full house",
                file: "audience.jpg",
                bytes: include_bytes!("../../../../../examples/forge/media/meetups/audience.jpg"),
                alternative_text: None,
                credit: None,
            },
        ],
    ),
    (
        1,
        &[Photo {
            name: "Tuning at the tables",
            file: "workshop.jpg",
            bytes: include_bytes!("../../../../../examples/forge/media/meetups/workshop.jpg"),
            alternative_text: Some("Three people tune a database on their laptops"),
            credit: Some("An Pham"),
        }],
    ),
];

/// The signature of The Forge Loft's caretaker, Quang Dinh, on the organiser's tablet.
const ROOM_RETURN: (&str, &[u8]) = (
    "signatures/quang-dinh.png",
    include_bytes!("../../../../../examples/forge/media/signatures/quang-dinh.png"),
);

const MEETUPS: [Event; 8] = [
    Event {
        title: "Rust in production: the first year",
        kind: MeetupKind::Talk,
        level: Level::Intermediate,
        venue: Some(0),
        days: -120,
        capacity: Some(80),
        reserved_seats: 6,
        price: None,
        topics: &["Rust", "Operations"],
        keywords: Some("rust,production,hanoi"),
        languages: &["vi", "en"],
        audiences: &[Audience::Experts, Audience::Teams],
        blurb: "Two teams look back on a year of running Rust services.",
        speakers: &[
            (
                "Lan Phan",
                "Shipping Rust to production",
                30,
                Some("lan.phan@example.net"),
                Some("lanphan"),
            ),
            ("Marco Rossi", "Observability without a GC", 25, None, Some("mrossi")),
        ],
        agenda: &[
            ("Doors open", (18, 0), 30),
            ("Shipping Rust to production", (18, 30), 30),
            ("Observability without a GC", (19, 0), 25),
            ("Questions and drinks", (19, 30), 45),
        ],
    },
    Event {
        title: "Hands-on PostgreSQL tuning",
        kind: MeetupKind::Workshop,
        level: Level::Advanced,
        venue: Some(1),
        days: -90,
        capacity: Some(30),
        reserved_seats: 4,
        price: Some(150_000),
        topics: &["PostgreSQL", "Performance"],
        keywords: Some("postgresql,tuning,workshop"),
        languages: &["en"],
        audiences: &[Audience::Experts],
        blurb: "Bring a laptop and a slow query; leave with a fast one.",
        speakers: &[(
            "Aisha Rahman",
            "Reading query plans",
            90,
            Some("aisha.rahman@example.net"),
            None,
        )],
        agenda: &[
            ("Setup", (9, 0), 30),
            ("Reading query plans", (9, 30), 90),
            ("Indexes that pay", (11, 0), 60),
        ],
    },
    Event {
        title: "The Forge summer social",
        kind: MeetupKind::Social,
        level: Level::Open,
        venue: Some(2),
        days: -60,
        capacity: None,
        reserved_seats: 0,
        price: None,
        topics: &["Community"],
        keywords: None,
        languages: &["vi"],
        audiences: &[Audience::Beginners, Audience::Students, Audience::Teams],
        blurb: "Readers, writers and editors by the river.",
        speakers: &[],
        agenda: &[
            ("Welcome", (17, 30), 15),
            ("Lightning talks", (17, 45), 45),
            ("Dinner", (18, 30), 90),
        ],
    },
    Event {
        title: "Accessible React forms",
        kind: MeetupKind::Workshop,
        level: Level::Beginner,
        venue: Some(3),
        days: -30,
        capacity: Some(40),
        reserved_seats: 2,
        price: None,
        topics: &["Frontend", "Accessibility"],
        keywords: Some("react,accessibility,forms"),
        languages: &["en"],
        audiences: &[Audience::Beginners, Audience::Students],
        blurb: "Labels, errors and focus: forms everyone can fill in.",
        speakers: &[(
            "Grace Lim",
            "Forms that talk",
            45,
            Some("grace.lim@example.net"),
            Some("gracelim"),
        )],
        agenda: &[
            ("Forms that talk", (18, 30), 45),
            ("Fixing a real form", (19, 15), 60),
            ("Wrap-up", (20, 15), 15),
        ],
    },
    Event {
        title: "Type-safe admin panels",
        kind: MeetupKind::Talk,
        level: Level::Intermediate,
        venue: None,
        days: -10,
        capacity: None,
        reserved_seats: 0,
        price: None,
        topics: &["Rust", "Laravel"],
        keywords: Some("admin,rust,laravel"),
        languages: &["en", "vi"],
        audiences: &[Audience::Teams],
        blurb: "Declaring an admin panel in Rust, streamed from the newsroom.",
        speakers: &[("Linh Tran", "From schema to screen", 40, Some("test@example.com"), None)],
        agenda: &[
            ("From schema to screen", (19, 0), 40),
            ("Live questions", (19, 40), 20),
            ("Roadmap", (20, 0), 15),
        ],
    },
    Event {
        title: "WebAssembly beyond the browser",
        kind: MeetupKind::Talk,
        level: Level::Intermediate,
        venue: Some(0),
        days: 6,
        capacity: Some(80),
        reserved_seats: 8,
        price: None,
        topics: &["WebAssembly", "Rust"],
        keywords: Some("webassembly,wasi,rust"),
        languages: &["vi", "en"],
        audiences: &[Audience::Experts, Audience::Teams],
        blurb: "Components, WASI and the server side of WebAssembly.",
        speakers: &[
            (
                "Bao Le",
                "Components in practice",
                30,
                Some("contributor@example.com"),
                Some("baole"),
            ),
            ("Hana Sato", "WASI for the rest of us", 30, None, Some("hanasato")),
        ],
        agenda: &[
            ("Doors open", (18, 0), 30),
            ("Components in practice", (18, 30), 30),
            ("WASI for the rest of us", (19, 0), 30),
            ("Panel", (19, 30), 30),
            ("Drinks", (20, 0), 60),
        ],
    },
    Event {
        title: "Year-end editors' social",
        kind: MeetupKind::Social,
        level: Level::Open,
        venue: Some(1),
        days: 21,
        capacity: Some(120),
        reserved_seats: 10,
        price: None,
        topics: &["Community"],
        keywords: None,
        languages: &["vi", "en"],
        audiences: &[Audience::Beginners, Audience::Teams],
        blurb: "The year's best stories, read by the people who wrote them.",
        speakers: &[],
        agenda: &[
            ("Welcome", (18, 0), 15),
            ("Readings", (18, 15), 60),
            ("Party", (19, 15), 120),
        ],
    },
    Event {
        title: "Masterclass: async Rust internals",
        kind: MeetupKind::Workshop,
        level: Level::Masterclass,
        venue: Some(0),
        days: 35,
        capacity: Some(20),
        reserved_seats: 2,
        price: None,
        topics: &["Rust", "Async"],
        keywords: Some("rust,async,tokio"),
        languages: &["en"],
        audiences: &[Audience::Experts],
        blurb: "Futures, wakers and executors, from the inside.",
        speakers: &[(
            "Arjun Mehta",
            "Inside an executor",
            120,
            Some("arjun.mehta@example.net"),
            Some("arjunm"),
        )],
        agenda: &[
            ("Futures and wakers", (9, 0), 90),
            ("Building an executor", (10, 45), 120),
            ("Review", (13, 30), 30),
        ],
    },
];

/// Hanoi is seven hours ahead of UTC, all year.
const HANOI_OFFSET: i8 = 7;

/// The topics that the editors keep, in their order, by their English and Vietnamese names.
const TOPICS: [(&str, &str); 10] = [
    ("Rust", "Rust"),
    ("Laravel", "Laravel"),
    ("Frontend", "Giao diện"),
    ("PostgreSQL", "PostgreSQL"),
    ("WebAssembly", "WebAssembly"),
    ("Async", "Bất đồng bộ"),
    ("Performance", "Hiệu năng"),
    ("Operations", "Vận hành"),
    ("Accessibility", "Khả năng tiếp cận"),
    ("Community", "Cộng đồng"),
];

/// The events desk: four venues with their photos, the meetups' topics, and eight meetups, five past and three
/// upcoming, one online and one paid, with their topics, programmes, speakers, the first two's photos, and the
/// caretaker's signature for the first one's room. The community team has yet to hand back the next three.
#[seeder]
pub async fn events() -> laravel::Result<()> {
    let public = storage::disk("public")?;
    public.put(SLIDES.0, SLIDES.1).await?;

    let library = laravel::resolve::<MediaLibrary>().await?;
    let names = spatie_tags::Tags::new("en")?;
    let mut topics = BTreeMap::new();
    for (en, vi) in TOPICS {
        let topic = names.create(json!({ "en": en, "vi": vi }), Some("topic")).await?;
        topics.insert(en, topic.id);
    }

    let mut venues = Vec::with_capacity(VENUES.len());
    for place in &VENUES {
        for (path, bytes) in place.photos {
            public.put(path, bytes).await?;
        }
        let details: Vec<(String, String)> = place
            .details
            .iter()
            .map(|(key, value)| (key.to_string(), value.to_string()))
            .collect();
        let venue = create!(Venue {
            name: place.name,
            address: place.address,
            city: place.city,
            country_code: place.country_code,
            postal_code: place.postal_code,
            phone: place.phone,
            website: format!(
                "https://example.com/venues/{}",
                place.city.to_lowercase().replace(' ', "-")
            ),
            capacity: place.capacity,
            amenities: place.amenities.to_vec(),
            details,
            photos: place
                .photos
                .iter()
                .map(|(path, _)| path.to_string())
                .collect::<Vec<_>>(),
            latitude: place.latitude,
            longitude: place.longitude,
        })
        .await?;
        venues.push(venue);
    }

    for (index, event) in MEETUPS.iter().enumerate() {
        let (hour, minute) = event.agenda.first().map_or((18, 30), |(_, start, _)| *start);
        let starts_at = at(event.days, hour - HANOI_OFFSET, minute)?;
        let online = event.venue.is_none();
        let meetup = create!(Meetup {
            venue_id: event.venue.map(|venue| venues[venue].id),
            title: event.title,
            kind: event.kind,
            level: event.level,
            starts_at,
            ends_at: starts_at + 3.hours(),
            registration_closes_at: starts_at - 24.hours(),
            online,
            stream_url: online.then_some("https://example.com/?live=admin-panels"),
            stream_key: online.then_some("live_forge_2f9c41"),
            capacity: event.capacity,
            reserved_seats: event.reserved_seats,
            paid: event.price.is_some(),
            price: event.price,
            hashtags: event
                .topics
                .iter()
                .map(|topic| topic.to_lowercase())
                .collect::<Vec<_>>(),
            keywords: event.keywords,
            languages: strings(event.languages),
            audiences: event.audiences.to_vec(),
            description: description(event.blurb),
            slides: if index == 0 {
                vec![SLIDES.0.to_owned()]
            } else {
                Vec::new()
            },
            slide_names: if index == 0 {
                BTreeMap::from([(SLIDES.0.to_owned(), SLIDES_NAME.to_owned())])
            } else {
                BTreeMap::new()
            },
            speakers: event.speakers.iter().map(speaker).collect::<Vec<_>>(),
            created_at: at(event.days.min(0) - 45, 2, 0)?,
        })
        .await?;
        let assigned: Vec<i64> = event.topics.iter().map(|topic| topics[topic]).collect();
        meetup.taggable().attach(&assigned).await?;
        for photo in PHOTOS
            .iter()
            .filter(|(at, _)| *at == index)
            .flat_map(|(_, photos)| *photos)
        {
            let texts = [("alt", photo.alternative_text), ("credit", photo.credit)];
            let texts: Map<String, Value> = texts
                .into_iter()
                .filter_map(|(key, text)| Some((key.to_owned(), text?.into())))
                .collect();
            library
                .add_media_from_bytes(&ModelRef::from_model(&meetup)?, photo.file, photo.bytes)
                .using_name(photo.name)
                .with_custom_properties(texts.into())
                .to_media_collection("photos", None)
                .await?;
        }
        if index == 0 {
            room_return(&meetup).await?;
        }
        let past = event.days < 0;
        for (position, (title, (hour, minute), minutes)) in (1..).zip(event.agenda) {
            create!(AgendaItem {
                meetup_id: meetup.id,
                title: *title,
                starts_at: civil::time(*hour, *minute, 0, 0),
                minutes: *minutes,
                position,
                confirmed: past || position <= 2,
            })
            .await?;
        }
    }

    // The newsroom's latest post invites its readers to the next meetup with its card.
    let next = Meetup::query()
        .filter(Meetup::starts_at.ge(Timestamp::now()))
        .order_by(Meetup::starts_at.asc())
        .first()
        .await?;
    let latest = Post::query().latest(Post::created_at).first().await?;
    if let Some((meetup, mut post)) = next.zip(latest) {
        let card = format!(
            r#"<div data-type="customBlock" data-id="meetup-card" data-config="{{&quot;meetup_id&quot;:{}}}"></div>"#,
            meetup.id
        );
        let content = format!("{}{card}", post.content.as_deref().unwrap_or_default());
        post.update().content(Some(content)).await?;
    }

    Ok(())
}

/// The caretaker signs at the end of the evening, as the Signature plugin stores it.
async fn room_return(meetup: &Meetup) -> laravel::Result<()> {
    let (path, picture) = ROOM_RETURN;
    storage::disk("local")?.put(path, picture).await?;
    db::table("halogen_signatures")
        .insert(values! {
            record_type: Meetup::META.morph,
            record_id: meetup.id,
            name: "room_return",
            signer: "Quang Dinh",
            method: "drawn",
            statement: STATEMENT,
            disk: "local",
            path: path,
            collected_by: member("moderator@example.com").await?.id.to_string(),
            signed_at: meetup.ends_at.unwrap_or(meetup.starts_at),
        })
        .await?;
    Ok(())
}

fn strings(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| value.to_string()).collect()
}

/// A paragraph as TipTap JSON, as the meetup form's rich editor writes it.
fn description(text: &str) -> Value {
    json!({
        "type": "doc",
        "content": [{ "type": "paragraph", "content": [{ "type": "text", "text": text }] }],
    })
}

fn speaker(&(name, topic, minutes, email, github): &SpeakerRow) -> Speaker {
    Speaker {
        name: name.to_owned(),
        topic: topic.to_owned(),
        minutes,
        email: email.map(str::to_owned),
        keynote: email.is_some(),
        github: github.map(str::to_owned),
        headshot: None,
    }
}
