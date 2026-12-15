//! The traces that the operations team reads of the newsroom's posts: each stage of a request, its
//! policy check, validation, write and query, opens a span that names the resource and the action,
//! and never carries what a post holds.

use std::collections::BTreeMap;
use std::fmt::Debug;
use std::sync::{Arc, Mutex};

use app::admin::resources::PostResource;
use app::models::{Post, Role};
use halogen::action::DeleteBulkAction;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;
use tracing::field::{Field, Visit};
use tracing::span::{Attributes, Id};
use tracing::{Dispatch, Subscriber};
use tracing_subscriber::layer::{Context, Layer, SubscriberExt};

use crate::support::{draft, forge, new_post, staff};

/// A span's name, with its attributes as text.
type Recorded = (String, BTreeMap<String, String>);

/// The spans that open.
#[derive(Clone, Default)]
struct Spans(Arc<Mutex<Vec<Recorded>>>);

impl<S: Subscriber> Layer<S> for Spans {
    fn on_new_span(&self, attributes: &Attributes<'_>, _: &Id, _: Context<'_, S>) {
        let mut fields = Fields::default();
        attributes.record(&mut fields);
        let name = attributes.metadata().name().to_owned();
        self.0.lock().unwrap().push((name, fields.0));
    }
}

impl Spans {
    /// Halogen's spans since the last call, as `(name, action)`, after checking that each names the
    /// resource `posts` and that none carries `secret`.
    #[track_caller]
    fn take(&self, secret: &str) -> Vec<(String, String)> {
        let spans = std::mem::take(&mut *self.0.lock().unwrap());
        let mut stages = Vec::new();
        for (name, fields) in spans.into_iter().filter(|(name, _)| name.starts_with("halogen.")) {
            assert_eq!(
                fields.get("halogen.resource").map(String::as_str),
                Some("posts"),
                "{name}"
            );
            assert!(
                !fields.values().any(|value| value.contains(secret)),
                "{name}: {fields:?}"
            );
            let action = fields
                .get("halogen.action")
                .cloned()
                .expect("every span names its action");
            if !stages.contains(&(name.clone(), action.clone())) {
                stages.push((name, action));
            }
        }
        stages
    }
}

#[derive(Default)]
struct Fields(BTreeMap<String, String>);

impl Visit for Fields {
    fn record_str(&mut self, field: &Field, value: &str) {
        self.0.insert(field.name().to_owned(), value.to_owned());
    }

    fn record_debug(&mut self, field: &Field, value: &dyn Debug) {
        self.0.insert(field.name().to_owned(), format!("{value:?}"));
    }
}

/// `(name, action)` for each of the spans `names` of `action`.
fn stages(action: &str, names: &[&str]) -> Vec<(String, String)> {
    names
        .iter()
        .map(|name| (format!("halogen.{name}"), action.to_owned()))
        .collect()
}

#[laravel::test]
async fn each_stage_of_a_posts_request_has_its_span_without_the_posts_values(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let secret = "Embargoed scoop";
    let spans = Spans::default();
    let recorder = Dispatch::new(tracing_subscriber::registry().with(spans.clone()));
    // `tracing` caches whether a span is on where it first opens. With one dispatcher, it asks the
    // thread that opens it first, which may be another test's, with none; with two, it asks both, so
    // a second one, which records nothing, keeps Halogen's spans on for this test's thread.
    let _second = Dispatch::new(tracing_subscriber::registry());
    let _default = tracing::dispatcher::set_default(&recorder);

    app.halogen()
        .tenant(&forge)
        .store::<PostResource>(new_post(&editor, secret))
        .acting_as_past_challenge(&editor)
        .await
        .assert_redirect();
    assert_eq!(spans.take(secret), stages("store", &["authorize", "validate", "write"]));

    app.halogen()
        .tenant(&forge)
        .index::<PostResource>()
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen();
    assert_eq!(spans.take(secret), stages("index", &["authorize", "query"]));

    app.halogen()
        .tenant(&forge)
        .export::<PostResource>()
        .acting_as_past_challenge(&editor)
        .follow_redirects()
        .await
        .assert_ok()
        .assert_see(secret);
    assert_eq!(spans.take(secret), stages("export", &["authorize", "query"]));

    // A bulk delete checks each selected post, the published one that it skips too, in its span.
    let published = create!(Post::factory().published() { user: &editor, title: secret })
        .recycle(&forge)
        .await?;
    let unpublished = draft(&editor, secret).await?;
    app.halogen()
        .tenant(&forge)
        .call_bulk_action::<PostResource, DeleteBulkAction>([published.id, unpublished.id], ())
        .acting_as_past_challenge(&editor)
        .from("/admin/forge/posts")
        .await
        .assert_redirect();
    let bulk = spans.take(secret);
    let action = &bulk.first().expect("the bulk delete has spans").1;
    assert_eq!(bulk, stages(action, &["query", "authorize", "write"]));
    Ok(())
}
