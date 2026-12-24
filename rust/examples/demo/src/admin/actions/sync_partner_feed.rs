use halogen::action::ResourceAction;
use halogen::{Action, ActionDefinition, ActionResult, Icon};
use laravel::auth::Access;
use laravel::config::Section;
use laravel::db;
use laravel::http::client;
use laravel::lang;
use serde::Deserialize;

use crate::admin::resources::PostResource;
use crate::models::{Post, PostPolicy, Publication, User};

/// Where the syndication partners offer their articles to the magazine.
#[derive(Clone, Section)]
pub struct PartnerFeedConfig {
    /// The partners' feed, a JSON list of articles.
    #[env("PARTNER_FEED_URL", default = "https://partners.theforge.example/feed.json")]
    pub url: String,
}

/// An article of the partners' feed.
#[derive(Deserialize)]
struct FeedArticle {
    title: String,
    /// Where the article first ran, which files it: the post that holds it is the syndicated post.
    url: String,
    excerpt: Option<String>,
}

/// Pulls the partners' feed into the posts: each new article becomes a draft of the editor's, filed
/// by its original URL, and an article filed before takes the feed's title and teaser. The import does
/// the same from the spreadsheet that a partner sends instead.
#[derive(Action)]
pub struct SyncPartnerFeed;

impl ResourceAction<PostResource> for SyncPartnerFeed {
    type Input = ();

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition
            .label("Sync partner feed")
            .icon(Icon::RefreshCw)
            .past_label("Synced the partner feed")
            .requires_confirmation()
            .modal_description("New articles become drafts, and those already filed take the feed's title and teaser.")
    }

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ok(PostPolicy::sync_partner_feed(user))
    }

    async fn handle(user: &User, _input: ()) -> laravel::Result<ActionResult> {
        let url = laravel::config().section::<PartnerFeedConfig>().url.clone();
        let feed = client::get(&url)
            .ensure_successful()
            .await
            .and_then(|response| response.json::<Vec<FeedArticle>>());
        let articles = match feed {
            Ok(articles) => articles,
            Err(error) => {
                laravel::report(error);
                return Ok(ActionResult::danger(lang::get!(
                    "The partners' feed doesn't answer. Try again later."
                )));
            }
        };
        // The partner syndicates to the title whose posts the editor syncs.
        let publication = halogen::tenancy::key::<Publication>()?;
        // A filed article is locked as it's read, so that an editor's save waits for the sync's.
        let (filed, updated) = db::transaction_with_attempts(3, async |_| {
            let (mut filed, mut updated) = (0, 0);
            for article in &articles {
                let found = Post::query()
                    .filter(Post::publication_id.eq(publication))
                    .filter(Post::canonical_url.eq(article.url.as_str()))
                    .lock_for_update()
                    .first()
                    .await?;
                match found {
                    Some(mut post) => {
                        let lock_version = post.lock_version + 1;
                        post.update()
                            .title(article.title.clone())
                            .excerpt(article.excerpt.clone())
                            .lock_version(lock_version)
                            .await?;
                        updated += 1;
                    }
                    None => {
                        Post::create()
                            .publication_id(publication)
                            .user_id(user.id)
                            .title(article.title.clone())
                            .excerpt(article.excerpt.clone())
                            .canonical_url(Some(article.url.clone()))
                            .await?;
                        filed += 1;
                    }
                }
            }
            Ok((filed, updated))
        })
        .await?;
        Ok(ActionResult::success(lang::get!(
            "Synced the partner feed: :filed new, :updated updated.",
            filed = filed,
            updated = updated
        )))
    }
}
