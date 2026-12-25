//! The keys under which the browser keeps a resource's schema: two schemas that differ never share one, whoever
//! asks, in whichever language and on whichever page, since a shared key would show one member another's.

use std::collections::HashMap;

use app::models::{Issue, IssueStatus, Role, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::Value;

use crate::support::{anvil, draft, forge, staff};

/// The schemas that the browser keeps, by their keys.
#[derive(Default)]
struct KeptSchemas(HashMap<String, Value>);

impl KeptSchemas {
    /// The key of the schema of the page at `url`, or `None` when `member` may not open it.
    async fn read(&mut self, app: &Application, url: &str, member: &User, described: &str) -> Option<String> {
        let response = app.get(url).acting_as_past_challenge(member).await;
        if response.status().as_u16() != 200 {
            return None;
        }
        let page = response.assert_halogen();
        let key = page
            .page()
            .metadata
            .once_props
            .iter()
            .find(|(_, state)| state.prop == "resource")
            .map(|(key, _)| key.clone())
            .unwrap_or_else(|| panic!("{described}: the browser doesn't keep the schema of {url}"));
        let schema = page.prop("resource").expect("a whole visit sends the schema").clone();
        if let Some(kept) = self.0.get(&key) {
            assert_eq!(*kept, schema, "{described}: {key} stands for two schemas at {url}");
        }
        self.0.insert(key.clone(), schema);
        Some(key)
    }

    fn of(&self, resource: &str) -> usize {
        let prefix = format!("halogen.schema.{resource}.");
        self.0.keys().filter(|key| key.starts_with(&prefix)).count()
    }
}

#[laravel::test]
async fn two_schemas_that_differ_never_share_a_key(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    anvil().await?;
    let writer = staff(Role::Author).await?;
    let post = draft(&writer, "Boards of the month").await?;
    let mut pages: Vec<String> = [
        "/write/forge/drafts",
        "/write/forge/drafts/create",
        "/admin/anvil/posts",
    ]
    .map(str::to_owned)
    .into();
    for resource in [
        "posts",
        "comments",
        "categories",
        "tags",
        "meetups",
        "venues",
        "subscribers",
        "issues",
        "staff",
    ] {
        pages.push(format!("/admin/forge/{resource}"));
        pages.push(format!("/admin/forge/{resource}/create"));
    }
    pages.push(format!("/admin/forge/posts/{}", post.id));
    pages.push(format!("/admin/forge/posts/{}/edit", post.id));
    // A sent issue's form is locked.
    for status in [IssueStatus::Draft, IssueStatus::Sent] {
        let issue = create!(Issue::factory() { status: status }).recycle(&forge).await?;
        pages.push(format!("/admin/forge/issues/{}/edit", issue.id));
    }

    let mut kept = KeptSchemas::default();
    // One reader is enough for the other language, whose words no role changes: the admin, who opens every page.
    for (role, locale) in [
        (Role::Admin, "en"),
        (Role::Admin, "vi"),
        (Role::Editor, "en"),
        (Role::Author, "en"),
        (Role::Contributor, "en"),
        (Role::Moderator, "en"),
        (Role::Viewer, "en"),
    ] {
        let mut member = staff(role).await?;
        member
            .update()
            .locale(locale.to_owned())
            .portal_locale(locale.to_owned())
            .await?;
        let described = format!("{role:?} in {locale}");
        let mut keys = HashMap::new();
        for url in &pages {
            keys.insert(url.as_str(), kept.read(&app, url, &member, &described).await);
        }
        let posts = "/admin/forge/posts";
        assert!(keys[posts].is_some(), "{described}");
        assert_eq!(
            keys[posts],
            kept.read(&app, posts, &member, &described).await,
            "{described}"
        );
    }
    // An admin's posts show their fee, an editor's don't, and each language words its own.
    let posts = kept.of("posts");
    assert!(
        posts >= 3,
        "the posts have {posts} schemas over the roles and the languages"
    );
    Ok(())
}
