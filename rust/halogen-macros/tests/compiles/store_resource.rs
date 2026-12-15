use crate::support::User;
use halogen::action::{Actions, BulkActions, DeleteAction, DeleteBulkAction, EditAction};
use halogen::form::{Form, Rule, Rules, TextInput};
use halogen::store::{Capability, RecordStore, Stored};
use halogen::table::{SourcePage, SourceQuery, Table, TableSource, TextColumn};
use halogen::{ResourceAuthorization, ResourceIdentity, ResourcePage};
use laravel::auth::policy;
use serde::Serialize;

/// An image of a disk's folder, keyed by its path.
#[derive(Clone, Serialize, halogen::Row)]
pub struct MediaFile {
    #[row(key)]
    pub path: String,
    pub name: String,
    pub size: i64,
}

/// The folder, which renames and deletes its images and creates none.
pub struct MediaStore;

impl TableSource<User> for MediaStore {
    type Row = MediaFile;

    const SORTABLE: &'static [&'static str] = &["path", "name", "size"];
    const SEARCHABLE: bool = true;

    async fn records(&self, _query: &SourceQuery, _user: &User) -> laravel::Result<SourcePage<MediaFile>> {
        Ok(SourcePage {
            rows: Vec::new(),
            total: Some(0),
        })
    }
}

impl RecordStore<User> for MediaStore {
    const CAPABILITIES: &'static [Capability] = &[Capability::Find, Capability::Update, Capability::Delete];

    async fn find(&self, _key: &str, _user: &User) -> laravel::Result<Option<MediaFile>> {
        Ok(None)
    }

    async fn update(
        &self,
        key: &str,
        _version: Option<&str>,
        _data: halogen::form::FormData<MediaFile>,
        _user: &User,
    ) -> laravel::Result<Stored<MediaFile>> {
        Err(laravel::Error::msg(format!("no image `{key}`")))
    }

    async fn delete(&self, _key: &str, _user: &User) -> laravel::Result<()> {
        Ok(())
    }
}

pub struct MediaPolicy;

#[policy]
impl MediaPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn view(_user: &User, _file: &MediaFile) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        false
    }

    pub async fn update(user: &User, _file: &MediaFile) -> bool {
        user.id == 1
    }

    pub fn delete(user: &User, _file: &MediaFile) -> laravel::Result<bool> {
        Ok(user.id == 1)
    }
}

#[halogen::resource(
    store = MediaStore,
    policy = MediaPolicy,
    user = User,
    slug = "media",
    record_title_attribute = MediaFile::name,
    navigation_icon = halogen::Icon::Image,
    without_create_page
)]
impl halogen::StoreHooks for MediaResource {
    fn form(form: Form<MediaFile>) -> Form<MediaFile> {
        form.components((TextInput::new(MediaFile::name).required(),))
    }

    fn table(table: Table<MediaFile>) -> Table<MediaFile> {
        table.columns((
            TextColumn::new(MediaFile::name).searchable().sortable(),
            TextColumn::new(MediaFile::size).sortable(),
        ))
    }

    fn rules(_user: &User, _file: Option<&MediaFile>) -> Rules<MediaFile> {
        Rules::new().field(MediaFile::name, [Rule::not_one_of([".", ".."])])
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<EditAction>().add::<DeleteAction>()
    }

    fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
        actions.add::<DeleteBulkAction>()
    }
}

#[test]
fn a_store_resource_has_what_its_store_can_do() {
    let resource = MediaResource::default();
    assert_eq!(ResourceIdentity::<User>::slug(&resource), "media");
    assert!(
        ResourceIdentity::<User>::problems(&resource).is_empty(),
        "{:?}",
        ResourceIdentity::<User>::problems(&resource)
    );
    assert!(!ResourceAuthorization::<User>::has_create_page(&resource));
    let _: fn(ResourcePage<'_, str>) -> laravel::Result<String> = MediaResource::url;
}
