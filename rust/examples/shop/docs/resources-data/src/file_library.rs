//! The samples of docs/resources/file-library.md.

pub mod models {
    //#region resources/file-library/models
    use laravel::model::{BelongsTo, model};

    /// A folder of the library, on its own or in another one.
    #[model]
    pub struct Folder {
        pub id: i64,
        pub name: String,
        pub parent_id: Option<i64>,

        #[belongs_to(foreign_key = "parent_id")]
        pub parent: BelongsTo<Option<Folder>>,
    }

    /// A picture that many records may use.
    #[model]
    pub struct Asset {
        pub id: i64,
        pub title: String,
        /// The path of the picture on the `public` disk.
        pub file: String,
        pub folder_id: Option<i64>,

        #[belongs_to]
        pub folder: BelongsTo<Option<Folder>>,
    }

    /// An email campaign, which opens with a picture of the library.
    #[model]
    pub struct Campaign {
        pub id: i64,
        pub name: String,
        pub picture_id: i64,

        #[belongs_to]
        pub picture: BelongsTo<Asset>,
    }
    //#endregion resources/file-library/models
}

pub mod policies {
    use super::models::{Asset, Campaign, Folder};

    //#region resources/file-library/policy
    use laravel::auth::policy;

    use crate::models::User;

    pub struct AssetPolicy;

    #[policy]
    impl AssetPolicy {
        pub fn view_any(_user: &User) -> bool {
            true
        }

        pub fn create(_user: &User) -> bool {
            true
        }

        pub fn update(user: &User, _asset: &Asset) -> bool {
            user.is_admin()
        }

        pub fn delete(user: &User, _asset: &Asset) -> bool {
            user.is_admin()
        }
    }
    //#endregion resources/file-library/policy

    pub struct FolderPolicy;

    #[policy]
    impl FolderPolicy {
        pub fn view_any(_user: &User) -> bool {
            true
        }

        pub fn create(_user: &User) -> bool {
            true
        }

        pub fn update(user: &User, _folder: &Folder) -> bool {
            user.is_admin()
        }

        pub fn delete(user: &User, _folder: &Folder) -> bool {
            user.is_admin()
        }
    }

    pub struct CampaignPolicy;

    #[policy]
    impl CampaignPolicy {
        pub fn view_any(_user: &User) -> bool {
            true
        }

        pub fn create(_user: &User) -> bool {
            true
        }

        pub fn update(_user: &User, _campaign: &Campaign) -> bool {
            true
        }

        pub fn delete(_user: &User, _campaign: &Campaign) -> bool {
            true
        }
    }
}

pub mod assets {
    use super::models::{Asset, Folder};
    use super::policies::AssetPolicy;

    //#region resources/file-library/assets
    use halogen::Icon;
    use halogen::form::{FileUpload, Form, Select, TextInput};
    use halogen::table::{ImageColumn, SelectFilter, Table, TextColumn};

    #[halogen::resource(
        model = Asset,
        policy = AssetPolicy,
        navigation_label = "Library",
        navigation_icon = Icon::Images,
        record_title_attribute = Asset::title
    )]
    impl halogen::ResourceHooks for AssetResource {
        fn form(form: Form<Asset>) -> Form<Asset> {
            form.components((
                TextInput::new(Asset::title).required().max_length(255),
                FileUpload::new(Asset::file)
                    .image()
                    .disk("public")
                    .directory("library")
                    .required(),
                Select::tree(Asset::folder_id, Folder::name, Folder::parent_id)
                    .label("Folder"),
            ))
        }

        fn table(table: Table<Asset>) -> Table<Asset> {
            table
                .columns((
                    ImageColumn::new(Asset::file)
                        .label("Picture")
                        .decorative()
                        .disk("public"),
                    TextColumn::new(Asset::title).searchable().sortable(),
                    TextColumn::relationship(Asset::folder, Folder::name)
                        .label("Folder")
                        .placeholder("No folder"),
                ))
                .filters([SelectFilter::relationship(Asset::folder, Folder::name)
                    .label("Folder")])
        }
    }
    //#endregion resources/file-library/assets
}

pub mod upload_pictures {
    use super::models::Asset;
    use super::policies::AssetPolicy;

    //#region resources/file-library/upload-pictures
    use std::collections::BTreeMap;
    use std::path::Path;

    use halogen::action::ResourceAction;
    use halogen::form::{FileUpload, Hidden};
    use halogen::{Action, ActionDefinition, ActionResult, Input};
    use laravel::auth::Access;
    use laravel::db::Json;
    use laravel::model::create;
    use serde::{Deserialize, Serialize};

    use crate::models::User;

    #[derive(Input, Serialize, Deserialize)]
    pub struct UploadPicturesInput {
        pub pictures: Json<Vec<String>>,
        /// The name that each file had on the user's computer, by its path.
        #[serde(default)]
        pub names: Json<BTreeMap<String, String>>,
    }

    /// Adds a record to the library for each picture.
    #[derive(Action)]
    pub struct UploadPictures;

    impl ResourceAction<AssetResource> for UploadPictures {
        type Input = UploadPicturesInput;

        fn definition(
            definition: ActionDefinition<(), UploadPicturesInput>,
        ) -> ActionDefinition<(), UploadPicturesInput> {
            definition.schema((
                FileUpload::new(UploadPicturesInput::pictures)
                    .image()
                    .disk("public")
                    .directory("library")
                    .required()
                    .max_files(20)
                    .store_file_names_in(UploadPicturesInput::names),
                Hidden::new(UploadPicturesInput::names),
            ))
        }

        async fn authorize(user: &User) -> laravel::Result<Access> {
            Ok(AssetPolicy::create(user).into())
        }

        async fn handle(
            _user: &User,
            input: UploadPicturesInput,
        ) -> laravel::Result<ActionResult> {
            let count = input.pictures.0.len();
            for file in input.pictures.0 {
                let name = input.names.0.get(&file).unwrap_or(&file);
                let title = Path::new(name).file_stem().unwrap_or_default();
                let title = title.to_string_lossy().into_owned();
                create!(Asset { title, file }).await?;
            }
            Ok(ActionResult::success(format!("Added {count} pictures.")))
        }
    }
    //#endregion resources/file-library/upload-pictures

    use halogen::action::Actions;
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    #[halogen::resource(
        model = Asset,
        policy = AssetPolicy,
        record_title_attribute = Asset::title
    )]
    impl halogen::ResourceHooks for AssetResource {
        fn form(form: Form<Asset>) -> Form<Asset> {
            form.components((
                TextInput::new(Asset::title).required(),
                FileUpload::new(Asset::file).disk("public").required(),
            ))
        }

        fn table(table: Table<Asset>) -> Table<Asset> {
            table.columns([TextColumn::new(Asset::title)])
        }

        //#region resources/file-library/upload-pictures-header
        fn index_header_actions(
            actions: Actions<AssetResource>,
            _configuration: &(),
        ) -> Actions<AssetResource> {
            actions.add_resource_action::<UploadPictures>()
        }
        //#endregion resources/file-library/upload-pictures-header
    }
}

pub mod folders {
    use super::models::Folder;
    use super::policies::FolderPolicy;

    //#region resources/file-library/folders
    use halogen::Icon;
    use halogen::form::{Form, Select, TextInput};
    use halogen::table::{Table, TextColumn};

    #[halogen::resource(
        model = Folder,
        policy = FolderPolicy,
        simple,
        navigation_icon = Icon::FolderTree,
        record_title_attribute = Folder::name
    )]
    impl halogen::ResourceHooks for FolderResource {
        fn form(form: Form<Folder>) -> Form<Folder> {
            form.components((
                TextInput::new(Folder::name).required().max_length(255),
                Select::tree(Folder::parent_id, Folder::name, Folder::parent_id)
                    .label("Inside")
                    .ignore_record(),
            ))
        }

        fn table(table: Table<Folder>) -> Table<Folder> {
            table.columns((
                TextColumn::new(Folder::name).searchable().sortable(),
                TextColumn::relationship(Folder::parent, Folder::name)
                    .label("Inside")
                    .placeholder("Top level"),
            ))
        }
    }
    //#endregion resources/file-library/folders
}

pub mod campaigns {
    use halogen::form::{Form, Select, TextInput};
    use halogen::table::{Table, TextColumn};

    use super::assets::AssetResource;
    use super::models::{Asset, Campaign};
    use super::policies::CampaignPolicy;

    #[halogen::resource(
        model = Campaign,
        policy = CampaignPolicy,
        record_title_attribute = Campaign::name
    )]
    impl halogen::ResourceHooks for CampaignResource {
        //#region resources/file-library/choose
        fn form(form: Form<Campaign>) -> Form<Campaign> {
            form.components((
                TextInput::new(Campaign::name).required().max_length(255),
                Select::relationship(Campaign::picture_id, Asset::title)
                    .label("Picture")
                    .required()
                    .searchable()
                    .option_image_with(|asset: &Asset| {
                        Some(format!("/storage/{}", asset.file))
                    })
                    .table_select::<AssetResource>()
                    .create_option_form(),
            ))
        }
        //#endregion resources/file-library/choose

        fn table(table: Table<Campaign>) -> Table<Campaign> {
            table.columns([TextColumn::new(Campaign::name)])
        }
    }
}
