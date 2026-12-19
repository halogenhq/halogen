//! What the bench measures at each scale: the visits the staff make most, as the panel's own pages make them (Inertia
//! visits with the asset version), and the writes that touch the most rows.

use std::io::Write;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use app::admin::resources::{CommentResource, PostResource, SubscriberResource};
use app::models::{Post, Role, Subscriber, SubscriberStatus, User};
use flate2::Compression;
use flate2::write::GzEncoder;
use halogen::action::DeleteBulkAction;
use halogen::export::MAX_ROWS;
use halogen::table::SortDirection;
use halogen::testing::prelude::*;
use laravel::db::{self, AssertSqlSafe, Json};
use laravel::model::Model;
use laravel::model::{create, row};
use laravel::testing::prelude::*;
use laravel::testing::{TestRequest, TestResponse};
use laravel::time::ToSpan;
use laravel::{queue, storage};
use rustix::time::{ClockId, clock_gettime};

use crate::plans::{self, Planner};
use crate::report::{Case, Failed, Scale, thousands};
use crate::seed::forge;
use crate::{HEAP, POLICY_CALLS, QUERIES, Settings};

/// The keys that one bulk delete selects: a page of the subscribers list, which selects the current page only.
const BULK_KEYS: u64 = 50;

/// The most heap that a queued export of the posts may take, whatever the list's size: its jobs read their ranges
/// a page at a time, and they and the callback write the parts and the file as streams.
const QUEUED_EXPORT_HEAP_KB: usize = 16 * 1024;

pub async fn run(
    app: &Application,
    settings: &Settings,
    planner: &mut Planner,
    rows: u64,
    seed_seconds: f64,
) -> laravel::Result<Scale> {
    let admin = staff(Role::Admin).await?;
    let moderator = staff(Role::Moderator).await?;
    let forge = forge().await?;
    let version = app
        .get("/admin/forge")
        .acting_as_past_challenge(&admin)
        .await
        .assert_inertia()
        .page()
        .version
        .clone();
    let visit = |request: TestRequest| {
        request
            .header("x-inertia", "true")
            .header("x-inertia-version", &version)
    };
    let panel = || app.halogen::<User>().tenant(&forge);
    let mut run = Run {
        settings,
        planner,
        indexes: plans::Indexes::of(&settings.engine).await?,
        scale: Scale {
            rows,
            seed_seconds,
            cases: Vec::new(),
            failed: Vec::new(),
        },
    };

    // The subscribers: the long list the community team works in, at its defaults, searched, sorted and filtered. The
    // list loads its records after its page (`lazy_loaded`), so each case measures the partial reload that the
    // browser makes for them once the page is in, which runs the list's queries.
    let page = visit(
        panel()
            .index::<SubscriberResource>()
            .acting_as_past_challenge(&moderator),
    )
    .await
    .assert_inertia();
    let records = page
        .page()
        .metadata
        .deferred_props
        .values()
        .find(|props| props.iter().any(|prop| prop == "records"))
        .map(|props| props.join(","))
        .ok_or_else(|| laravel::Error::msg("the subscribers list loads its records with its page"))?;
    let reload = |request: TestRequest| {
        visit(request)
            .header("x-inertia-partial-component", "Halogen/Resources/Index")
            .header("x-inertia-partial-data", &records)
    };
    run.visit("subscribers: list", async |_| {
        Ok(reload(
            panel()
                .index::<SubscriberResource>()
                .acting_as_past_challenge(&moderator),
        ))
    })
    .await;
    run.visit("subscribers: search", async |_| {
        Ok(reload(
            panel()
                .search("pham")
                .index::<SubscriberResource>()
                .acting_as_past_challenge(&moderator),
        ))
    })
    .await;
    run.visit("subscribers: sort by name", async |_| {
        Ok(reload(
            panel()
                .sort_computed("name", SortDirection::Asc)
                .index::<SubscriberResource>()
                .acting_as_past_challenge(&moderator),
        ))
    })
    .await;
    run.visit("subscribers: filter", async |_| {
        let list = panel()
            .filter(Subscriber::status, SubscriberStatus::Pending)
            .filter(Subscriber::confirmed_at, false);
        Ok(reload(
            list.index::<SubscriberResource>().acting_as_past_challenge(&moderator),
        ))
    })
    .await;
    // A page deep in the list, turned from the one before it, which carries the total that the list counted.
    let readers = Subscriber::query()
        .filter(Subscriber::publication_id.eq(forge.id))
        .count()
        .await?;
    run.visit("subscribers: deep page", async |_| {
        Ok(reload(
            panel()
                .query([("page", (readers / 50 / 2).max(1)), ("total", readers)])
                .index::<SubscriberResource>()
                .acting_as_past_challenge(&moderator),
        ))
    })
    .await;

    // A reader the team adds from a meetup's sign-up sheet, who confirmed there.
    let last: i64 = Subscriber::query().max(Subscriber::id).await?.unwrap_or_default();
    let mut sent = 0;
    let stored = run
        .measure("subscribers: store", async |sample| {
            sent += 1;
            Ok(panel()
                .store::<SubscriberResource>(
                    FormData::new()
                        .set(Subscriber::email, format!("added.{sample}.{last}@bench.example.org"))
                        .set(Subscriber::first_name, "Mai")
                        .set(Subscriber::status, SubscriberStatus::Subscribed)
                        .set(Subscriber::interests, Json(vec!["events".to_owned()])),
                )
                .acting_as_past_challenge(&moderator))
        })
        .await
        .is_some();
    let added = Subscriber::query().filter(Subscriber::id.gt(last)).delete().await?;
    if stored && added != sent {
        run.fail(
            "subscribers: store",
            format!("{added} subscribers were added by {sent} requests"),
        );
    }

    // A page of readers deleted at once, from rows added for each request and gone after it.
    run.measure("subscribers: bulk delete", async |sample| {
        let first: i64 = Subscriber::query().max(Subscriber::id).await?.unwrap_or_default();
        Subscriber::insert((0..BULK_KEYS).map(|index| {
            row!(Subscriber {
                publication_id: forge.id,
                email: format!("leaving.{sample}.{index}.{first}@bench.example.org"),
                first_name: "Leaving",
            })
        }))
        .await?;
        let keys = Subscriber::query()
            .filter(Subscriber::id.gt(first))
            .pluck(Subscriber::id)
            .await?;
        Ok(panel()
            .call_bulk_action::<SubscriberResource, DeleteBulkAction>(keys, ())
            .acting_as_past_challenge(&moderator))
    })
    .await;
    let left = Subscriber::query().filter(Subscriber::id.gt(last)).delete().await?;
    if left > 0 {
        run.fail(
            "subscribers: bulk delete",
            format!("{left} selected subscribers were left"),
        );
    }

    // The posts: the editors' list, numbered and counted, searched, sorted and filtered, and the bell's reload.
    let short = run
        .visit("posts: list", async |_| {
            Ok(visit(panel().index::<PostResource>().acting_as_past_challenge(&admin)))
        })
        .await
        .map(|case| case.allocations);
    // A page of 40 rows more, whose allocations above the first page's are those rows'.
    let long = run
        .visit("posts: list of 50", async |_| {
            Ok(visit(
                panel()
                    .query([("per_page", 50)])
                    .index::<PostResource>()
                    .acting_as_past_challenge(&admin),
            ))
        })
        .await;
    if let (Some(short), Some(long)) = (short, long) {
        long.allocations_per_row = Some(long.allocations.saturating_sub(short) / 40);
    }
    // A visit back to the list, whose schema and sidebar the browser keeps from the one before.
    let before = visit(panel().index::<PostResource>().acting_as_past_challenge(&admin))
        .await
        .assert_inertia();
    let kept: Vec<String> = before.page().metadata.once_props.keys().cloned().collect();
    let kept = kept.join(",");
    run.visit("posts: list again", async |_| {
        Ok(visit(panel().index::<PostResource>().acting_as_past_challenge(&admin))
            .header("x-inertia-except-once-props", &kept))
    })
    .await;
    // The fees of every post, which the list asks for after its page.
    run.visit("posts: summaries", async |_| {
        Ok(visit(panel().index::<PostResource>().acting_as_past_challenge(&admin))
            .header("x-inertia-partial-component", "Halogen/Resources/Index")
            .header("x-inertia-partial-data", "allSummaries"))
    })
    .await;
    run.visit("posts: search", async |_| {
        Ok(visit(
            panel()
                .search("kubernetes")
                .index::<PostResource>()
                .acting_as_past_challenge(&admin),
        ))
    })
    .await;
    run.visit("posts: search an author", async |_| {
        Ok(visit(
            panel()
                .search("linh tran")
                .index::<PostResource>()
                .acting_as_past_challenge(&admin),
        ))
    })
    .await;
    // A reader's dish, searched as an editor types it, without its accents, which the full-text index folds. No seeded
    // post names it, so the case files one and takes it away after.
    if settings.measures("posts: search for pho") {
        let title = "Phở Hà Nội, from the stall to the stack";
        let pho = create!(Post {
            publication_id: forge.id,
            user_id: admin.id,
            title,
            slug: "pho-ha-noi-from-the-stall-to-the-stack",
            excerpt: Some(title.to_owned()),
            content: Some(format!("<p>{title}.</p>")),
        })
        .await?;
        let search_pho = || {
            visit(
                panel()
                    .search("pho")
                    .index::<PostResource>()
                    .acting_as_past_challenge(&admin),
            )
        };
        run.visit("posts: search for pho", async |_| Ok(search_pho())).await;
        let shown = search_pho().await;
        let found = serde_json::from_str::<serde_json::Value>(&shown.text())
            .ok()
            .and_then(|page| {
                page.pointer("/props/records/data")?
                    .as_array()
                    .map(|records| records.iter().any(|record| record["id"].as_i64() == Some(pho.id)))
            })
            .unwrap_or_default();
        if !found {
            run.fail("posts: search for pho", format!("didn't find \"{title}\""));
        }
        Post::query().filter(Post::id.eq(pho.id)).delete().await?;
    }

    // The oldest posts, on the list's last page, which the list reads from its end.
    let total = Post::query().filter(Post::publication_id.eq(forge.id)).count().await?;
    run.visit("posts: last page", async |_| {
        Ok(visit(
            panel()
                .query([("page", total.div_ceil(10).max(1)), ("total", total)])
                .index::<PostResource>()
                .acting_as_past_challenge(&admin),
        ))
    })
    .await;
    // P47 T47.2: what the list's page reads of its posts and their authors, as the models that a list hydrates from
    // every column, against the columns that the list shows, which a projection would read alone. PostgreSQL counts
    // the bytes of each row as text.
    if settings.engine == "postgres" && settings.measures("posts: page of whole rows") {
        let listed = visit(panel().index::<PostResource>().acting_as_past_challenge(&admin))
            .await
            .assert_inertia();
        let shown = shown_columns(&listed.page().props)?;
        let page = Page {
            publication: forge.id,
            size: listed.page().props["records"]["per_page"].as_u64().unwrap_or(10),
            shown,
        };
        run.read("posts: page of whole rows", page.bytes(false).await?, async || {
            page.whole().await
        })
        .await;
        run.read("posts: page of shown columns", page.bytes(true).await?, async || {
            page.projected().await
        })
        .await;
    }
    run.visit("posts: sort by title", async |_| {
        Ok(visit(
            panel()
                .sort(Post::title, SortDirection::Asc)
                .index::<PostResource>()
                .acting_as_past_challenge(&admin),
        ))
    })
    .await;
    run.visit("posts: sort by author", async |_| {
        Ok(visit(
            panel()
                .sort_relationship(Post::user, User::name, SortDirection::Asc)
                .index::<PostResource>()
                .acting_as_past_challenge(&admin),
        ))
    })
    .await;
    run.visit("posts: filter", async |_| {
        Ok(visit(
            panel()
                .filter(Post::published, true)
                .index::<PostResource>()
                .acting_as_past_challenge(&admin),
        ))
    })
    .await;
    run.visit("posts: bell reload", async |_| {
        Ok(visit(panel().index::<PostResource>().acting_as_past_challenge(&admin))
            .header("x-inertia-partial-component", "Halogen/Resources/Index")
            .header("x-inertia-partial-data", "unreadDatabaseNotificationsCount"))
    })
    .await;
    let post: i64 = Post::query().max(Post::id).await?.unwrap_or_default();
    run.visit("posts: edit", async |_| {
        Ok(visit(
            panel().edit::<PostResource>(post).acting_as_past_challenge(&admin),
        ))
    })
    .await;

    // The CSV of the whole list: streamed up to the row cap, and above it queued. A queued export's request queues the
    // job that plans it, which queues its batch; the sample then runs the plan, the batch's jobs and its callback one
    // after the other, as a worker would, out of the request and its time limit; the sample's time and heap take them
    // all. A user may start ten exports a minute, so each sample starts a minute after the last, once the last sample's
    // file is gone from the files disk. The clock stays where the last sample left it: the limiter has counted those
    // minutes, and a clock taken back to the present would find the next scale's exports throttled.
    let posts = Post::query().filter(Post::publication_id.eq(forge.id)).count().await?;
    let is_queued = posts > MAX_ROWS;
    let name = if is_queued {
        "posts: queued export"
    } else {
        "posts: export"
    };
    let queue = is_queued.then(queue::fake);
    let export = run
        .measure_then(
            name,
            async |_| {
                app.travel(61.seconds());
                storage::disk("local")?.delete_directory("halogen-files").await?;
                Ok(panel()
                    .export::<PostResource>()
                    .acting_as_past_challenge(&admin)
                    .follow_redirects())
            },
            async || {
                let Some(queue) = &queue else {
                    return Ok(());
                };
                let plan = queue.queued_export_plan::<PostResource, _>();
                if let Some(error) = app.job(plan).await.error() {
                    return Err(laravel::Error::msg(format!("the export's plan failed: {error:#}")));
                }
                let (jobs, finished) = queue.queued_export::<PostResource, _>();
                for job in jobs {
                    if let Some(error) = app.job(job).await.error() {
                        return Err(laravel::Error::msg(format!("a job of the export failed: {error:#}")));
                    }
                }
                app.callback(finished.clone()).then().await?;
                app.callback(finished).finally().await
            },
        )
        .await;
    let heap_kb = export.map(|export| {
        export.rows = Some(posts);
        export.peak_heap_kb
    });
    drop(queue);
    if let Some(heap_kb) = heap_kb
        && is_queued
        && heap_kb > QUEUED_EXPORT_HEAP_KB
    {
        run.fail(
            name,
            format!(
                "took {} KB of heap for {} posts, above the {QUEUED_EXPORT_HEAP_KB} KB that any list may take",
                heap_kb,
                thousands(posts)
            ),
        );
    }

    // The moderation queue, whose Post filter and tab badges read the posts and the comments. The moderator's default
    // view, their spam sweep, redirects the list to its tab, which the browser follows.
    run.visit("comments: list", async |_| {
        Ok(visit(panel().index::<CommentResource>().acting_as_past_challenge(&moderator)).follow_redirects())
    })
    .await;

    // The dashboard, whose widgets aggregate the posts, the comments and the subscribers.
    run.visit("dashboard", async |_| {
        Ok(visit(app.get("/admin/forge").acting_as_past_challenge(&admin)))
    })
    .await;

    Ok(run.scale)
}

/// The seed's staff member with `role`.
async fn staff(role: Role) -> laravel::Result<User> {
    User::query()
        .filter(User::role.eq(role))
        .order_by(User::id)
        .first_or_fail()
        .await
}

// The columns of a post that the list's rows carry, with the key, the author's key and the version.
fn shown_columns(props: &serde_json::Map<String, serde_json::Value>) -> laravel::Result<Vec<&'static str>> {
    let row = props["records"]["data"][0]
        .as_object()
        .ok_or_else(|| laravel::Error::msg("the posts list shows no post"))?;
    let columns = <Post as Model>::META.columns.iter().map(|column| column.name);
    let always = ["id", "user_id", "lock_version"];
    Ok(columns
        .filter(|name| always.contains(name) || row.contains_key(*name))
        .collect())
}

/// The first page of a publication's posts, newest first, and their authors.
struct Page {
    publication: i64,
    size: u64,
    shown: Vec<&'static str>,
}

impl Page {
    fn posts(&self, columns: &str) -> String {
        format!(
            "select {columns} from posts where publication_id = {} order by id desc limit {}",
            self.publication, self.size
        )
    }

    fn authors(&self, columns: &str) -> String {
        let keys = format!("select user_id from ({}) page", self.posts("user_id"));
        format!("select {columns} from users where id in ({keys})")
    }

    // The bytes of the page's rows and of their authors' as text, each of every column or of those that it shows.
    async fn bytes(&self, projected: bool) -> laravel::Result<usize> {
        let (posts, authors) = if projected {
            (self.posts(&self.shown.join(", ")), self.authors("id, name"))
        } else {
            (self.posts("*"), self.authors("*"))
        };
        let mut bytes = 0;
        for read in [posts, authors] {
            let sql = format!("select coalesce(sum(octet_length(row::text)), 0)::bigint from ({read}) row");
            let rows = db::default_connection()?.query(AssertSqlSafe(sql)).select().await?;
            let read: i64 = rows.first().map_or(Ok(0), |row| row.try_get(0))?;
            bytes += usize::try_from(read).unwrap_or_default();
        }
        Ok(bytes)
    }

    // The posts and their authors as the models of the list, hydrated from every column.
    async fn whole(&self) -> laravel::Result<()> {
        let posts: Vec<Post> = Post::query()
            .filter(Post::publication_id.eq(self.publication))
            .order_by(Post::id.desc())
            .limit(self.size)
            .get()
            .await?;
        let authors: Vec<i64> = posts.iter().map(|post| post.user_id).collect();
        let _: Vec<User> = User::query().filter(User::id.is_in(authors)).get().await?;
        Ok(())
    }

    // The columns that the list shows of the posts, and the key and the name of their authors.
    async fn projected(&self) -> laravel::Result<()> {
        let connection = db::default_connection()?;
        connection
            .query(AssertSqlSafe(self.posts(&self.shown.join(", "))))
            .select()
            .await?;
        connection
            .query(AssertSqlSafe(self.authors("id, name")))
            .select()
            .await?;
        Ok(())
    }
}

struct Run<'a> {
    settings: &'a Settings,
    planner: &'a mut Planner,
    indexes: Option<plans::Indexes>,
    scale: Scale,
}

impl Run<'_> {
    /// Measures the visit `name`, an Inertia page the panel answers with, and returns its numbers, or records why it
    /// failed.
    async fn visit(
        &mut self,
        name: &str,
        request: impl AsyncFnMut(usize) -> laravel::Result<TestRequest>,
    ) -> Option<&mut Case> {
        self.case(name, Answer::Page, request, async || Ok(())).await
    }

    /// Measures the write or the download `name`, which the panel answers with a redirect or a file, and returns its
    /// numbers, or records why it failed.
    async fn measure(
        &mut self,
        name: &str,
        request: impl AsyncFnMut(usize) -> laravel::Result<TestRequest>,
    ) -> Option<&mut Case> {
        self.measure_then(name, request, async || Ok(())).await
    }

    /// Measures the case `name` as [`measure`](Self::measure) does, where `then` finishes each sample's work after
    /// its response, as the queued jobs that a worker would run, within the sample's time and heap.
    async fn measure_then(
        &mut self,
        name: &str,
        request: impl AsyncFnMut(usize) -> laravel::Result<TestRequest>,
        then: impl AsyncFnMut() -> laravel::Result<()>,
    ) -> Option<&mut Case> {
        self.case(name, Answer::Done, request, then).await
    }

    /// Samples the case `name` when `BENCH_CASES` leaves it in, keeps its numbers, and fails it when it didn't answer,
    /// or when one of its plans lacks an index that it counts on.
    async fn case(
        &mut self,
        name: &str,
        answer: Answer,
        request: impl AsyncFnMut(usize) -> laravel::Result<TestRequest>,
        then: impl AsyncFnMut() -> laravel::Result<()>,
    ) -> Option<&mut Case> {
        if !self.settings.measures(name) {
            return None;
        }
        match self.sample(name, answer, request, then).await {
            Ok(case) => {
                let (engine, rows, indexes) = (&self.settings.engine, self.scale.rows, self.indexes.as_ref());
                if let Err(error) = plans::check(engine, name, rows, &case.plans, indexes) {
                    self.fail(name, error);
                }
                self.scale.cases.push(case);
                self.scale.cases.last_mut()
            }
            Err(error) => {
                self.fail(name, format!("{error:#}"));
                None
            }
        }
    }

    /// Times `read`, two queries that bring `bytes` from the database, when `BENCH_CASES` leaves `name` in.
    async fn read(&mut self, name: &str, bytes: usize, mut read: impl AsyncFnMut() -> laravel::Result<()>) {
        if !self.settings.measures(name) {
            return;
        }
        let Settings {
            min_samples,
            max_samples,
            case_seconds,
            ..
        } = *self.settings;
        let started = Instant::now();
        let mut times = Vec::new();
        let mut heap = Vec::new();
        while times.len() < max_samples
            && (times.len() < min_samples || started.elapsed() < Duration::from_secs_f64(case_seconds))
        {
            let start = HEAP.start();
            let began = Instant::now();
            if let Err(error) = read().await {
                return self.fail(name, format!("{error:#}"));
            }
            times.push(began.elapsed());
            heap.push(HEAP.since(&start).peak);
        }
        times.sort();
        self.scale.cases.push(Case {
            name: name.to_owned(),
            samples: times.len(),
            p50_ms: millis(percentile(&times, 50)),
            p99_ms: millis(percentile(&times, 99)),
            cpu_ms: 0.0,
            queries: 2,
            policy_calls: None,
            rows_read: None,
            bytes,
            gzip_bytes: 0,
            peak_heap_kb: percentile(&sorted(heap), 50) / 1024,
            allocations: 0,
            allocated_kb: 0,
            allocations_per_row: None,
            rows: None,
            plans: Vec::new(),
        });
    }

    fn fail(&mut self, name: &str, error: String) {
        eprintln!("{name} failed: {error}");
        self.scale.failed.push(Failed {
            name: name.to_owned(),
            error: error.lines().next().unwrap_or_default().to_owned(),
        });
    }

    /// Sends the request that `request` prepares for each sample, then runs `then`, after one that warms the pools
    /// and caches as a running server has them, until the case has its most samples, or at least its fewest and its
    /// time is up. Only sending the request and `then` count: `request` may write the rows the request needs first.
    async fn sample(
        &mut self,
        name: &str,
        answer: Answer,
        mut request: impl AsyncFnMut(usize) -> laravel::Result<TestRequest>,
        mut then: impl AsyncFnMut() -> laravel::Result<()>,
    ) -> laravel::Result<Case> {
        let Settings {
            min_samples,
            max_samples,
            case_seconds,
            ..
        } = *self.settings;
        let started = Instant::now();
        let capture = self.planner.start().await?;
        let mut sent = 0;
        let captured = async {
            if capture.reconnected() {
                check(&request(sent).await?.await, answer)?;
                then().await?;
                sent += 1;
            }
            request(sent).await
        }
        .await;
        let captured = match captured {
            Ok(captured) => captured,
            Err(error) => {
                capture.stop().await?;
                return Err(error);
            }
        };
        sent += 1;
        let (response, statements) = capture.run(async { captured.await }).await?;
        check(&response, answer)?;
        then().await?;
        // A capture that closed the connections leaves the pools cold, which only a quick request's samples would show.
        if self.planner.reconnects() && started.elapsed() < Duration::from_secs_f64(case_seconds) {
            check(&request(sent).await?.await, answer)?;
            then().await?;
            sent += 1;
        }

        let (mut times, mut cpu_times) = (Vec::new(), Vec::new());
        let (mut queries, mut policy_calls) = (Vec::new(), Vec::new());
        let (mut heap, mut allocations, mut allocated) = (Vec::new(), Vec::new(), Vec::new());
        let mut payload = None;
        while times.len() < max_samples
            && (times.len() < min_samples || started.elapsed() < Duration::from_secs_f64(case_seconds))
        {
            let request = request(times.len() + sent).await?;
            QUERIES.store(0, Ordering::Relaxed);
            POLICY_CALLS.store(0, Ordering::Relaxed);
            let start = HEAP.start();
            let cpu = cpu_time();
            let began = Instant::now();
            let response = request.await;
            check(&response, answer)?;
            then().await?;
            times.push(began.elapsed());
            cpu_times.push(cpu_time().saturating_sub(cpu));
            let taken = HEAP.since(&start);
            heap.push(taken.peak);
            allocations.push(taken.calls);
            allocated.push(taken.bytes);
            queries.push(QUERIES.load(Ordering::Relaxed));
            policy_calls.push(POLICY_CALLS.load(Ordering::Relaxed));
            payload.get_or_insert_with(|| response.text().into_bytes());
        }

        let payload = payload.unwrap_or_default();
        times.sort();
        Ok(Case {
            name: name.to_owned(),
            samples: times.len(),
            p50_ms: millis(percentile(&times, 50)),
            p99_ms: millis(percentile(&times, 99)),
            cpu_ms: millis(percentile(&sorted(cpu_times), 50)),
            queries: *percentile(&sorted(queries), 50),
            policy_calls: Some(*percentile(&sorted(policy_calls), 50)),
            rows_read: plans::rows_read(&statements),
            bytes: payload.len(),
            gzip_bytes: gzip_len(&payload),
            peak_heap_kb: percentile(&sorted(heap), 50) / 1024,
            allocations: *percentile(&sorted(allocations), 50),
            allocated_kb: percentile(&sorted(allocated), 50) / 1024,
            allocations_per_row: None,
            rows: None,
            plans: self.planner.explain(statements).await,
        })
    }
}

/// What a case's request answers with when it works.
#[derive(Clone, Copy)]
enum Answer {
    /// The Inertia page a visit asked for.
    Page,
    /// The redirect or the file of a write.
    Done,
}

/// Fails the case on a response that isn't the page, the file or the redirect it expects, with the error behind it.
fn check(response: &TestResponse, answer: Answer) -> laravel::Result<()> {
    let status = response.status();
    let answered = match answer {
        Answer::Page => status.as_u16() == 200 && response.header("x-inertia") == Some("true"),
        Answer::Done => status.is_success() || status.is_redirection(),
    };
    match (answered, response.error()) {
        (true, _) => Ok(()),
        (false, Some(error)) => Err(laravel::Error::msg(format!("answered {status}: {error}"))),
        (false, None) => match response.header("location") {
            Some(location) => Err(laravel::Error::msg(format!("answered {status}, to {location}"))),
            None => Err(laravel::Error::msg(format!("answered {status}"))),
        },
    }
}

/// The CPU time of the process, in every thread.
fn cpu_time() -> Duration {
    Duration::try_from(clock_gettime(ClockId::ProcessCPUTime)).unwrap_or_default()
}

fn sorted<T: Ord>(mut values: Vec<T>) -> Vec<T> {
    values.sort();
    values
}

/// The nearest-rank percentile of sorted, non-empty `values`.
fn percentile<T>(values: &[T], percent: usize) -> &T {
    let rank = (values.len() * percent).div_ceil(100).max(1);
    &values[rank - 1]
}

fn millis(duration: &Duration) -> f64 {
    (duration.as_secs_f64() * 10_000.0).round() / 10.0
}

/// The size of `bytes` compressed as a server compresses them, with gzip's default level.
fn gzip_len(bytes: &[u8]) -> usize {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(bytes).expect("compressing into memory");
    encoder.finish().expect("compressing into memory").len()
}
