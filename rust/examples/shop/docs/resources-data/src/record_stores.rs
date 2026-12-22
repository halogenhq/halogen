//! The samples of docs/resources/custom-data-sources.md.

pub mod register_resource {
    //#region resources/record-stores/2
    use halogen::Icon;
    use halogen::table::{SortDirection, Table, TextColumn};
    use laravel::auth::{Access, policy};

    use crate::admin::Department;
    use crate::models::{Product, User};
    use crate::stores::{ProductPhoto, ProductPhotos};

    /// The photos that the product form uploads, which arrive and change through that
    /// form.
    #[halogen::resource(
        store = ProductPhotos,
        policy = ProductPhotoPolicy,
        slug = "photos",
        model_label = "photo",
        navigation_icon = Icon::Images,
        navigation_group = Department::Catalog,
        navigation_sort = 3,
        record_title_attribute = ProductPhoto::name,
        without_create_page,
        without_edit_page,
        without_view_page
    )]
    impl halogen::StoreHooks for ProductPhotoResource {
        fn table(table: Table<ProductPhoto>) -> Table<ProductPhoto> {
            table
                .columns((
                    TextColumn::new(ProductPhoto::name)
                        .label("File name")
                        .sortable()
                        .searchable(),
                    TextColumn::new(ProductPhoto::size)
                        .numeric(0)
                        .suffix(" bytes")
                        .sortable(),
                ))
                .default_sort(ProductPhoto::size, SortDirection::Desc)
                .paginated([25, 50])
        }
    }

    /// The whole team browses the photos, and an admin deletes those that no product
    /// shows.
    pub struct ProductPhotoPolicy;

    #[policy]
    impl ProductPhotoPolicy {
        pub fn view_any(_user: &User) -> bool {
            true
        }

        pub fn create(_user: &User) -> Access {
            Access::deny("Add a photo from its product's form.")
        }

        pub fn update(_user: &User, _photo: &ProductPhoto) -> Access {
            Access::deny("Change a photo from its product's form.")
        }

        pub async fn delete(
            user: &User,
            photo: &ProductPhoto,
        ) -> laravel::Result<Access> {
            if !user.is_admin() {
                return Ok(Access::deny("Only an admin deletes a photo."));
            }
            let path = format!("products/{}", photo.name);
            let shown = Product::query()
                .filter(Product::images.json_contains(path.as_str()))
                .exists()
                .await?;
            Ok(if shown {
                Access::deny(
                    "A product shows this photo: remove it from the product first.",
                )
            } else {
                Access::allow()
            })
        }
    }
    //#endregion resources/record-stores/2
}

pub mod write_records {
    use halogen::form::FormData;
    use halogen::store::{Capability, RecordStore, Stored};
    use halogen::table::{SourcePage, SourceQuery, TableSource};
    use laravel::db::{self, col, values};
    use laravel::str;
    use serde::Serialize;

    use crate::models::User;

    /// A notice on the storefront, which the website's own application keeps.
    #[derive(Debug, Clone, PartialEq, Serialize, halogen::Row)]
    pub struct Notice {
        #[row(key)]
        pub key: String,
        pub body: String,
        pub revision: i64,
    }

    #[derive(Debug, Default)]
    pub struct Notices;

    fn notice((key, body, revision): (String, String, i64)) -> Notice {
        Notice {
            key,
            body,
            revision,
        }
    }

    impl TableSource<User> for Notices {
        type Row = Notice;

        async fn records(
            &self,
            query: &SourceQuery,
            _user: &User,
        ) -> laravel::Result<SourcePage<Notice>> {
            let rows = db::table("storefront_notices")
                .select(["key", "body", "revision"])
                .order_by("key")
                .offset(query.offset())
                .limit(query.per_page)
                .get::<(String, String, i64)>()
                .await?;
            Ok(SourcePage {
                rows: rows.into_iter().map(notice).collect(),
                total: None,
            })
        }
    }

    //#region resources/custom-data-sources/write
    impl RecordStore<User> for Notices {
        const CAPABILITIES: &'static [Capability] = &[
            Capability::Find,
            Capability::Create,
            Capability::Update,
            Capability::Exists,
        ];

        async fn find(&self, key: &str, _user: &User) -> laravel::Result<Option<Notice>> {
            let row = db::table("storefront_notices")
                .select(["key", "body", "revision"])
                .filter(col("key").eq(key))
                .first::<(String, String, i64)>()
                .await?;
            Ok(row.map(notice))
        }

        async fn create(
            &self,
            data: FormData<Notice>,
            _user: &User,
        ) -> laravel::Result<Notice> {
            let created = Notice {
                key: str::ulid().to_string(),
                body: data.get(Notice::body).unwrap_or_default(),
                revision: 1,
            };
            db::table("storefront_notices")
                .insert(values! {
                    key: &created.key,
                    body: &created.body,
                    revision: created.revision,
                })
                .await?;
            Ok(created)
        }

        fn version(&self, notice: &Notice) -> Option<String> {
            Some(notice.revision.to_string())
        }

        async fn update(
            &self,
            key: &str,
            version: Option<&str>,
            data: FormData<Notice>,
            user: &User,
        ) -> laravel::Result<Stored<Notice>> {
            // Revisions start at 1, so a version that isn't one matches none.
            let revision: i64 = version
                .and_then(|version| version.parse().ok())
                .unwrap_or_default();
            let body: String = data.get(Notice::body).unwrap_or_default();
            let written = db::table("storefront_notices")
                .filter(col("key").eq(key))
                .filter(col("revision").eq(revision))
                .update(values! { body: body, revision: revision + 1 })
                .await?;
            let current = self
                .find(key, user)
                .await?
                .ok_or_else(|| laravel::abort(404))?;
            Ok(if written == 0 {
                Stored::Stale(current)
            } else {
                Stored::Saved(current)
            })
        }

        async fn exists(&self, key: &str) -> laravel::Result<bool> {
            db::table("storefront_notices")
                .filter(col("key").eq(key))
                .exists()
                .await
        }
    }
    //#endregion resources/custom-data-sources/write
}
