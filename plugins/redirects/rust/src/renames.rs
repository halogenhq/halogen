use laravel::event::Event;
use laravel::model::{Column, Deleted, Model, Updated, create, update};

use crate::{MissingPage, Redirect, RedirectStatus, paths};

/// A model whose records have a page on the website, as `impl HasLink for Post`. Name it to the plugin with
/// [`owner`](crate::Redirects::owner), which then keeps the old address of each renamed record:
///
/// ```ignore
/// impl HasLink for Post {
///     const COLUMN: Column<Self, String> = Self::slug;
///
///     async fn link(&self, slug: &str) -> laravel::Result<Option<String>> {
///         Ok(Some(format!("/blog/{slug}")))
///     }
/// }
/// ```
pub trait HasLink: Model {
    /// The column that the address follows, such as `slug`.
    const COLUMN: Column<Self, String>;

    /// The path of the record's page while the column holds `value`, such as `/blog/rust-in-2026`. None for a
    /// record without a page, such as a draft, which keeps no old address.
    fn link(&self, value: &str) -> impl Future<Output = laravel::Result<Option<String>>> + Send;
}

/// Keeps the old address of a renamed `M`, in the transaction that renames it.
pub(crate) async fn keep_old_link<M: HasLink>(event: Event<Updated<M>>) -> laravel::Result<()> {
    if !event.changes.has(M::COLUMN) {
        return Ok(());
    }
    let old = event.model.link(event.changes.old(M::COLUMN)).await?;
    let new = event.model.link(event.changes.new(M::COLUMN)).await?;
    let (Some(old), Some(new)) = (old, new) else {
        return Ok(());
    };
    let (from, to) = (paths::path_of(&old), paths::path_of(&new));
    if from == to || !paths::fits(&from) {
        return Ok(());
    }
    keep(&owner_of(&event.model), &from, &to, &new).await
}

/// Forgets the old addresses of a deleted `M`, which lead to a page that the website lost.
pub(crate) async fn forget_old_links<M: HasLink>(event: Event<Deleted<M>>) -> laravel::Result<()> {
    let (kind, key) = owner_of(&event.model);
    Redirect::query()
        .filter(Redirect::owner_type.eq(kind))
        .filter(Redirect::owner_id.eq(key))
        .delete()
        .await?;
    Ok(())
}

fn owner_of<M: Model>(record: &M) -> (&'static str, String) {
    (M::META.morph, M::META.key.get(record).to_string())
}

/// Leads `from` to `link`, whose path is `to`. The addresses that led to `from` lead straight there too, and `to`,
/// which has a page, leads nowhere else. A redirect of `from` that somebody added stays as they set it.
async fn keep((kind, key): &(&'static str, String), from: &str, to: &str, link: &str) -> laravel::Result<()> {
    Redirect::query()
        .filter(Redirect::from_path.eq(to))
        .filter(!Redirect::owner_type.is_null() | Redirect::to_path.eq(from))
        .delete()
        .await?;
    update!(Redirect::query().filter(Redirect::to_path.eq(from)) { to_path: link }).await?;

    let there = Redirect::query().filter(Redirect::from_path.eq(from)).first().await?;
    match there {
        Some(redirect) if redirect.owner_type.is_none() => return Ok(()),
        Some(mut redirect) => {
            update!(redirect {
                owner_type: Some((*kind).to_owned()),
                owner_id: Some(key.clone()),
                to_path: link,
                status: RedirectStatus::Permanent,
            })
            .await?;
        }
        None => {
            create!(Redirect {
                owner_type: Some((*kind).to_owned()),
                owner_id: Some(key.clone()),
                from_path: from,
                to_path: link,
            })
            .await?;
        }
    }
    MissingPage::forget(from).await
}
