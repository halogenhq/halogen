//#region resources/record-stores/1
use std::cmp::Ordering;

use halogen::store::{Capability, RecordStore};
use halogen::table::{SortDirection, SourcePage, SourceQuery, TableSource};
use laravel::container::singleton;
use laravel::storage::{self, Disk};
use laravel::stream::TryStreamExt;
use serde::Serialize;

use crate::models::User;

/// A product photo, named by its file name in the `public` disk's `products/` folder.
#[derive(Debug, Clone, PartialEq, Serialize, halogen::Row)]
pub struct ProductPhoto {
    #[row(key)]
    pub name: String,
    /// The file's size, in bytes.
    pub size: i64,
}

/// The photos that the product form uploads to the `public` disk's `products/` folder.
#[derive(Debug, Default)]
pub struct ProductPhotos;

#[singleton]
async fn product_photos() -> laravel::Result<ProductPhotos> {
    Ok(ProductPhotos)
}

/// The photo named `name`, or `None` when no file of the folder has that name.
async fn photo(disk: &Disk, name: &str) -> laravel::Result<Option<ProductPhoto>> {
    if name.is_empty() || name.starts_with('.') || name.contains(['/', '\\']) {
        return Ok(None);
    }
    let path = format!("products/{name}");
    if disk.missing(&path).await? {
        return Ok(None);
    }
    let size = i64::try_from(disk.size(&path).await?)?;
    Ok(Some(ProductPhoto {
        name: name.to_owned(),
        size,
    }))
}

impl TableSource<User> for ProductPhotos {
    type Row = ProductPhoto;

    const SORTABLE: &'static [&'static str] = &["name", "size"];
    const SEARCHABLE: bool = true;

    async fn records(
        &self,
        query: &SourceQuery,
        _user: &User,
    ) -> laravel::Result<SourcePage<ProductPhoto>> {
        let disk = storage::disk("public")?;
        let paths: Vec<String> = disk.files("products").try_collect().await?;
        let mut photos = Vec::with_capacity(paths.len());
        for path in &paths {
            let name = path.trim_start_matches("products/");
            if let Some(photo) = photo(&disk, name).await? {
                photos.push(photo);
            }
        }
        if let Some(search) = &query.search {
            let search = search.to_lowercase();
            photos.retain(|photo| photo.name.to_lowercase().contains(&search));
        }
        photos.sort_by(|a, b| {
            let mut order = Ordering::Equal;
            for &(field, direction) in &query.sort {
                let by = match field {
                    "size" => a.size.cmp(&b.size),
                    _ => a.name.cmp(&b.name),
                };
                order = order.then(match direction {
                    SortDirection::Desc => by.reverse(),
                    _ => by,
                });
            }
            order.then_with(|| a.name.cmp(&b.name))
        });
        let total = u64::try_from(photos.len())?;
        let rows = photos
            .into_iter()
            .skip(usize::try_from(query.offset())?)
            .take(usize::try_from(query.per_page)?)
            .collect();
        Ok(SourcePage {
            rows,
            total: Some(total),
        })
    }
}

impl RecordStore<User> for ProductPhotos {
    const CAPABILITIES: &'static [Capability] = &[Capability::Find, Capability::Delete];

    async fn find(
        &self,
        key: &str,
        _user: &User,
    ) -> laravel::Result<Option<ProductPhoto>> {
        photo(&storage::disk("public")?, key).await
    }

    async fn delete(&self, key: &str, _user: &User) -> laravel::Result<()> {
        let disk = storage::disk("public")?;
        if photo(&disk, key).await?.is_none() {
            return Err(laravel::abort(404));
        }
        disk.delete(&format!("products/{key}")).await
    }
}
//#endregion resources/record-stores/1
