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

    /// The path of the record's page while the column holds `value`, such as `/blog/rust-in-2026`. A whole URL
    /// counts from its path on. None for a record without a page, such as a draft, which keeps no old address.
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
    let (old, new) = (paths::relative(&old), paths::relative(&new));
    if paths::path_of(&old) == paths::path_of(&new) || !paths::fits(&paths::path_of(&old)) {
        return Ok(());
    }
    keep(&owner_of(&event.model), &old, &new).await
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

/// Leads the path of `old` to `link`. The addresses that led to the old one lead straight there too, and that of
/// `link`, which has a page, leads nowhere else. A redirect of the old address that somebody added stays as they set it.
async fn keep((kind, key): &(&'static str, String), old: &str, link: &str) -> laravel::Result<()> {
    let from = paths::path_of(old);
    // An earlier rename wrote the link as the model spells it, and somebody by hand perhaps the path.
    let to_old = [from.clone(), old.to_owned()];
    Redirect::query()
        .filter(Redirect::from_path.eq(paths::path_of(link)))
        .filter(!Redirect::owner_type.is_null() | Redirect::to_path.is_in(to_old.clone()))
        .delete()
        .await?;
    update!(Redirect::query().filter(Redirect::to_path.is_in(to_old)) { to_path: link }).await?;

    let there = Redirect::query()
        .filter(Redirect::from_path.eq(from.as_str()))
        .first()
        .await?;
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
                from_path: from.as_str(),
                to_path: link,
            })
            .await?;
        }
    }
    MissingPage::forget(&from).await
}
