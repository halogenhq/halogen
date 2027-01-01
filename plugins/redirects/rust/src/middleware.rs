use laravel::db::{self, col, values};
use laravel::http::{
    IntoResponse, Method, Next, Redirect as RedirectTo, Request, Response, StatusCode, header, middleware,
};
use laravel::rate_limit::{self, Limit};

use crate::rules::{self, Lead};
use crate::{MissingPage, Panels, Settings, paths};

/// How many missing pages the table holds.
const MOST_PAGES: u64 = 10_000;

/// Answers an address that the website has no page at with its redirect, and keeps the others for the
/// Missing pages. A page of the website always wins, since this looks only after a `404`.
#[middleware]
pub async fn answer_old_links(request: Request, next: Next) -> Response {
    let asked = Asked::of(&request);
    let response = next.run(request).await;
    let Some(asked) = asked.filter(|_| response.status() == StatusCode::NOT_FOUND) else {
        return response;
    };
    // A failed query leaves the visitor the website's own 404.
    match asked.answer().await {
        Ok(Some(redirect)) => redirect,
        Ok(None) => response,
        Err(error) => {
            laravel::report(error);
            response
        }
    }
}

struct Asked {
    path: String,
    query: Option<String>,
    host: String,
    origin: String,
    linked_from: Option<String>,
}

impl Asked {
    fn of(request: &Request) -> Option<Self> {
        (request.method() == Method::GET || request.method() == Method::HEAD).then(|| Self {
            path: paths::path_of(request.path()),
            query: request.uri().query().map(str::to_owned),
            host: request.host(),
            origin: request.origin(),
            linked_from: request.header(header::REFERER).map(str::to_owned),
        })
    }

    async fn answer(&self) -> laravel::Result<Option<Response>> {
        if laravel::resolve::<Panels>().await?.has(&self.host, &self.path) {
            return Ok(None);
        }
        let settings = Settings::current().await;
        match rules::lead(&self.path, &settings).await? {
            Lead::To {
                redirect,
                address,
                status,
            } => {
                if let Some(id) = redirect
                    && let Err(error) = count_visit(id).await
                {
                    laravel::report(error);
                }
                // A browser that kept a 301 would never see the address take its page back.
                let answer = RedirectTo::to(paths::location(&address, self.query.as_deref()))
                    .status(status.code())
                    .with_header(header::CACHE_CONTROL, "no-cache");
                Ok(Some(answer.into_response()))
            }
            Lead::Nowhere | Lead::Broken => {
                if settings.missing_pages && !paths::is_ignored(&self.path, &settings.ignored_paths) {
                    self.keep().await?;
                }
                Ok(None)
            }
        }
    }

    /// Counts the page among the missing ones, for as much as a minute allows.
    async fn keep(&self) -> laravel::Result<()> {
        // A `*` in an address that a visitor typed would become a whole section's redirect.
        if !paths::fits(&self.path) || self.path.contains('*') {
            return Ok(());
        }
        if rate_limit::attempt("halogen-redirects:visits", Limit::per_minute(300))
            .await?
            .is_err()
        {
            return Ok(());
        }
        let now = laravel::now().timestamp();
        let (own_link, other_link) = self.link();
        let counted = MissingPage::query()
            .filter(MissingPage::path.eq(&self.path))
            .update_values(values! { hits: col("hits") + 1, last_seen_at: now })
            .await?;
        if counted > 0 {
            return self.keep_link(own_link, other_link).await;
        }
        if rate_limit::attempt("halogen-redirects:pages", Limit::per_minute(10))
            .await?
            .is_err()
        {
            return Ok(());
        }
        if !has_room().await? {
            return Ok(());
        }
        db::table("halogen_missing_pages")
            .insert_or_ignore(values! {
                path: self.path.as_str(),
                hits: 1,
                has_own_link: own_link.is_some(),
                linked_from: own_link.or(other_link),
                first_seen_at: now,
                last_seen_at: now,
            })
            .await?;
        Ok(())
    }

    async fn keep_link(&self, own_link: Option<String>, other_link: Option<String>) -> laravel::Result<()> {
        let page = MissingPage::query().filter(MissingPage::path.eq(&self.path));
        match (own_link, other_link) {
            (Some(link), _) => {
                page.update_values(values! { linked_from: link, has_own_link: true })
                    .await?
            }
            (None, Some(link)) => {
                page.filter(MissingPage::linked_from.is_null())
                    .update_values(values! { linked_from: link })
                    .await?
            }
            (None, None) => 0,
        };
        Ok(())
    }

    /// The page that the visitor came from, without its query string: one of the website's own, or another's.
    fn link(&self) -> (Option<String>, Option<String>) {
        let Some(link) = self.linked_from.as_deref() else {
            return (None, None);
        };
        let link = link.split(['?', '#']).next().unwrap_or_default();
        if !(link.starts_with("http://") || link.starts_with("https://")) || !paths::fits(link) {
            return (None, None);
        }
        match link.strip_prefix(self.origin.as_str()) {
            Some(path) if path.is_empty() || path.starts_with('/') => (Some(paths::path_of(path)), None),
            _ => (None, Some(link.to_owned())),
        }
    }
}

/// Leaves `updated_at` alone, which is the version of a form that an editor has open.
async fn count_visit(id: i64) -> laravel::Result<()> {
    db::table("halogen_redirects")
        .filter(col("id").eq(id))
        .update(values! { hits: col("hits") + 1, last_hit_at: laravel::now().timestamp() })
        .await?;
    Ok(())
}

/// Whether the table takes another page. A full one loses the page that was asked for least: one that the website
/// doesn't link to first, and never an ignored one.
async fn has_room() -> laravel::Result<bool> {
    if MissingPage::query().count().await? < MOST_PAGES {
        return Ok(true);
    }
    let least = MissingPage::query()
        .filter(MissingPage::ignored_at.is_null())
        .order_by(MissingPage::has_own_link.asc())
        .order_by(MissingPage::hits.asc())
        .order_by(MissingPage::last_seen_at.asc())
        .value(MissingPage::id)
        .await?;
    let Some(id) = least else {
        return Ok(false);
    };
    MissingPage::query().filter(MissingPage::id.eq(id)).delete().await?;
    Ok(true)
}
