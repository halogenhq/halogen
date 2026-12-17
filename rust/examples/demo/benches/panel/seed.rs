//! The magazine at scale: the seed's staff, sections and records, grown to a number of The Forge's subscribers, posts
//! and comments each. The rows follow from their index alone, so that a run grows the same database from one scale to the next and
//! every run reads the same records.

use app::models::{
    Category, Comment, CommentStatus, EDITIONS, Post, Publication, Stage, Subscriber, SubscriberStatus, User,
    Visibility,
};
use laravel::db::{self, Json};
use laravel::model::{IntoRow, row};
use laravel::time::{Timestamp, ToSpan};

/// Rows per insert, well under the bind limits of every engine (32,766 parameters on SQLite).
const BATCH: u64 = 1_000;

/// The rows' dates spread over the three years before the run.
const SPREAD_SECONDS: u64 = 3 * 365 * 24 * 3600;

const FIRST_NAMES: [&str; 20] = [
    "Anh", "Binh", "Chau", "Dao", "Giang", "Hieu", "Huong", "Khanh", "Linh", "Long", "Mai", "Nam", "Nhung", "Phuc",
    "Quynh", "Tam", "Thao", "Trang", "Viet", "Yen",
];

const LAST_NAMES: [&str; 25] = [
    "Nguyen", "Tran", "Le", "Pham", "Hoang", "Huynh", "Phan", "Vu", "Vo", "Dang", "Bui", "Do", "Ho", "Ngo", "Duong",
    "Ly", "Tan", "Lim", "Wong", "Singh", "Kumar", "Silva", "Garcia", "Muller", "Smith",
];

const SUBJECTS: [&str; 20] = [
    "Rust",
    "PostgreSQL",
    "React",
    "WebAssembly",
    "Kubernetes",
    "TypeScript",
    "SQLite",
    "Tokio",
    "accessibility",
    "observability",
    "Laravel",
    "MySQL",
    "Inertia",
    "Tailwind",
    "Redis",
    "gRPC",
    "Linux",
    "Vite",
    "OAuth",
    "Docker",
];

const ANGLES: [&str; 10] = [
    "{} in production",
    "A field guide to {}",
    "What's new in {}",
    "Testing {} the hard way",
    "{} for the rest of us",
    "Scaling {} past a million rows",
    "Ten mistakes we made with {}",
    "Why we moved to {}",
    "{}: a year in review",
    "Debugging {} at 3 a.m.",
];

const REMARKS: [&str; 6] = [
    "Thanks, this saved me an afternoon.",
    "Could you share the benchmark's setup? I'd like to run it on our hardware.",
    "We hit the same issue last spring and ended up with a very similar fix.",
    "The second example doesn't compile for me on the latest release.",
    "Great write-up. A follow-up on deployment would be welcome.",
    "How does this compare with the approach from last month's issue?",
];

/// The Forge, whose pages the bench visits.
pub async fn forge() -> laravel::Result<Publication> {
    Publication::query()
        .filter(Publication::slug.eq("forge"))
        .first_or_fail()
        .await
}

/// Grows The Forge's subscribers, posts and comments to `rows` each, over what the database holds, on `engine`.
pub async fn grow(rows: u64, engine: &str) -> laravel::Result<()> {
    let now = laravel::now().timestamp();
    let forge = forge().await?.id;

    let subscribers = Subscriber::query()
        .filter(Subscriber::publication_id.eq(forge))
        .count()
        .await?;
    for start in (subscribers..rows).step_by(BATCH as usize) {
        let batch = (start..rows.min(start + BATCH))
            .map(|index| subscriber(forge, index, now))
            .collect::<laravel::Result<Vec<_>>>()?;
        Subscriber::insert(batch).await?;
    }

    let ours = || Post::query().filter(Post::publication_id.eq(forge));
    let posts = ours().count().await?;
    if posts < rows {
        let writers = User::query().order_by(User::id).pluck(User::id).await?;
        let sections = Category::query()
            .filter(Category::publication_id.eq(forge))
            .order_by(Category::id)
            .pluck(Category::id)
            .await?;
        for start in (posts..rows).step_by(BATCH as usize) {
            let batch = (start..rows.min(start + BATCH))
                .map(|index| post(forge, index, &writers, &sections, now))
                .collect::<laravel::Result<Vec<_>>>()?;
            Post::insert(batch).await?;
        }
    }

    let comments = Comment::query()
        .has_where(Comment::post, Post::publication_id.eq(forge))
        .count()
        .await?;
    if comments < rows {
        let posts = ours().order_by(Post::id).pluck(Post::id).await?;
        for start in (comments..rows).step_by(BATCH as usize) {
            let batch = (start..rows.min(start + BATCH))
                .map(|index| comment(index, &posts, now))
                .collect::<laravel::Result<Vec<_>>>()?;
            Comment::insert(batch).await?;
        }
    }

    // The planner's statistics, as a database that grew over time has them, so that a run doesn't measure the plans
    // it picks for tables it hasn't sampled yet.
    match engine {
        "mysql" | "mariadb" => {
            db::query!("ANALYZE TABLE subscribers, posts, comments")
                .statement()
                .await?
        }
        // Until a vacuum, new rows wait in a GIN index's pending list, which costs the index its place in a plan.
        "postgres" => db::query!("VACUUM ANALYZE").statement().await?,
        _ => db::query!("ANALYZE").statement().await?,
    };
    // MariaDB plans the posts' queries on a connection from the last scale as if the table hadn't grown, and they take
    // three times as long there as on one that opens now, as an application's connections do in their turn.
    db::default_connection()?.disconnect();
    Ok(())
}

/// A reader: most confirmed and subscribed, as the list opens on, and the others pending, gone or bounced.
fn subscriber(publication: i64, index: u64, now: Timestamp) -> laravel::Result<impl IntoRow<Subscriber>> {
    let hash = mix(index);
    let (first, last) = (*pick(&FIRST_NAMES, hash), *pick(&LAST_NAMES, hash >> 8));
    // Not the name's bits: each status would fill a stretch of the index by address, which starts with the name.
    let status = match (hash >> 32) % 20 {
        0 | 1 => SubscriberStatus::Unsubscribed,
        2..=4 => SubscriberStatus::Pending,
        5 => SubscriberStatus::Bounced,
        _ => SubscriberStatus::Subscribed,
    };
    let joined = ago(now, hash >> 16)?;
    Ok(row!(Subscriber {
        publication_id: publication,
        email: format!(
            "{}.{}.{index}@bench.example.org",
            first.to_lowercase(),
            last.to_lowercase()
        ),
        first_name: first,
        last_name: (!(hash >> 12).is_multiple_of(17)).then_some(last),
        status,
        interests: Json(vec![pick(&EDITIONS, hash >> 20).0.to_owned()]),
        locale: if hash.is_multiple_of(3) { "en" } else { "vi" },
        source: "website",
        confirmed_at: (status != SubscriberStatus::Pending).then(|| joined + 2.hours()),
        created_at: joined,
    }))
}

/// An article by one of the staff, half of them published, most of them filed in a section.
fn post(
    publication: i64,
    index: u64,
    writers: &[i64],
    sections: &[i64],
    now: Timestamp,
) -> laravel::Result<impl IntoRow<Post>> {
    let hash = mix(index ^ 0x005e_ed0f_9057);
    let subject = *pick(&SUBJECTS, hash);
    let title = format!(
        "{}, part {}",
        pick(&ANGLES, hash >> 8).replace("{}", subject),
        index / 200 + 1
    );
    let published = hash.is_multiple_of(2);
    let stage = match (published, (hash >> 4) % 3) {
        (true, _) => Stage::Ready,
        (false, 0) => Stage::Pitch,
        (false, 1) => Stage::Draft,
        _ => Stage::InReview,
    };
    let created = ago(now, hash >> 16)?;
    Ok(row!(Post {
        publication_id: publication,
        user_id: *pick(writers, hash >> 24),
        category_id: (!(hash >> 28).is_multiple_of(9)).then(|| *pick(sections, hash >> 32)),
        slug: format!("bench-{index}"),
        excerpt: Some(format!(
            "How the team behind The Forge works with {subject}, and what it learned on the way."
        )),
        content: Some(format!(
            "<p>{title}.</p><h2>Where to start</h2><p>Begin with the smallest change that teaches you something \
             about {subject}, measure it, and keep the notes: the next person to touch it will thank you. Most of \
             what we learned came from reading the source, not the release notes.</p><p>Next time, the parts we \
             left out.</p>",
        )),
        stage,
        published,
        published_at: published.then(|| created + 24.hours()),
        visibility: Visibility::Public,
        reading_time: Some(4 + (hash % 15) as i32),
        title,
        created_at: created,
    }))
}

/// A reader's comment on a post: most approved, some awaiting moderation, a few spam.
fn comment(index: u64, posts: &[i64], now: Timestamp) -> laravel::Result<impl IntoRow<Comment>> {
    let hash = mix(index ^ 0x00c0_ffee);
    let (first, last) = (*pick(&FIRST_NAMES, hash), *pick(&LAST_NAMES, hash >> 8));
    let status = match hash % 10 {
        0..=2 => CommentStatus::Pending,
        9 => CommentStatus::Spam,
        _ => CommentStatus::Approved,
    };
    Ok(row!(Comment {
        post_id: *pick(posts, hash >> 16),
        author_name: format!("{first} {last}"),
        author_email: format!("{}.{index}@bench.example.org", first.to_lowercase()),
        body: pick(&REMARKS, hash >> 12).to_owned(),
        status,
        ip_address: Some(format!("203.0.113.{}", hash % 250 + 1)),
        created_at: ago(now, hash >> 24)?,
    }))
}

/// The moment up to three years before `now` that `hash` picks.
fn ago(now: Timestamp, hash: u64) -> laravel::Result<Timestamp> {
    let seconds = i64::try_from(hash % SPREAD_SECONDS).unwrap_or_default();
    Ok(Timestamp::from_second(now.as_second() - seconds)?)
}

fn pick<T>(items: &[T], hash: u64) -> &T {
    &items[(hash % items.len() as u64) as usize]
}

/// SplitMix64: an index's well-spread hash, which makes each row's values without a random generator.
fn mix(index: u64) -> u64 {
    let mut hash = index.wrapping_add(0x9e37_79b9_7f4a_7c15);
    hash = (hash ^ (hash >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    hash = (hash ^ (hash >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    hash ^ (hash >> 31)
}
