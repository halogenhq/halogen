# File Library

Keep pictures and files in folders, and let many records use the same one.

## Introduction

A [file upload](../forms/file-upload.md) belongs to one record. If twenty campaigns open with the same picture, your team uploads it twenty times and replaces it twenty times.

You may build a library instead. Each picture is a record of its own with a title and a folder, and a campaign points to it. When someone replaces the picture in the library, every campaign shows the replacement.

This page builds a library of pictures in folders, and a form that chooses from it. It uses the fields and columns that you already know, so you may change any part of it. For documents, leave out the `image` rule of the upload.

:::note
If each record should have a copy of its own, you don't need a library. The [Media Library plugin](https://halogenhq.dev/plugins/media-library) has a field that copies a file from another record.
:::

## Creating the models

You need a model for the pictures and one for the folders. A folder may be inside another folder, so it has a relationship to its own model. Here a campaign uses a picture:

```rs title="src/models/library.rs"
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
```

Create the tables in a migration:

```rs title="database/migrations/2026_12_27_000001_create_library_tables.rs"
use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("folders", |table| {
            table.id();
            table.string("name");
            table
                .foreign_id("parent_id")
                .nullable()
                .references("folders");
        })
        .await?;
    tx.schema()
        .create("assets", |table| {
            table.id();
            table.string("title");
            table.string("file");
            table.foreign_id("folder_id").nullable().constrained();
        })
        .await?;
    tx.schema()
        .create("campaigns", |table| {
            table.id();
            table.string("name");
            table.foreign_id("picture_id").references("assets");
        })
        .await
}
```

The foreign keys protect your files. The database refuses to delete a picture that a campaign uses, or a folder that still holds a picture or another folder. Your team then sees "Other records use it. Change those first."

## Adding the library

The resource of the pictures has a file upload, and a [tree select](../forms/relationship-select.md#tree-selects) for the folder. The list shows each picture, with a filter by folder:

```rs title="src/admin/resources/assets.rs"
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
```

The upload and the column name the same disk. Files on the `public` disk have public URLs, so anyone with the URL can open them.

The resource of the folders only has a name and a parent, so its form opens over the list:

```rs title="src/admin/resources/folders.rs"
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
```

`ignore_record` leaves the folder itself out of the tree, so that nobody puts a folder inside itself.

## Adding several pictures at once

After a photo shoot, your team may have twenty pictures to add. A [resource action](../actions/index.md#running-an-action-without-a-record) takes them all in one upload, and creates a record for each:

```rs title="src/admin/actions/upload_pictures.rs"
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
```

Each picture needs a title. `store_file_names_in` keeps the name that each file had on the user's computer, so `Summer sale.png` becomes "Summer sale". The hidden field holds the names.

Add the action to the header of the list:

```rs title="src/admin/resources/assets.rs"
fn index_header_actions(
    actions: Actions<AssetResource>,
    _configuration: &(),
) -> Actions<AssetResource> {
    actions.add_resource_action::<UploadPictures>()
}
```

The button only appears for someone who may create a picture. The action asks the policy below.

## Deciding who can change a file

A change in the library reaches every record that uses the file. You may let the whole team add pictures, and only admins replace or delete them:

```rs title="src/policies/asset_policy.rs"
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
```

Write a policy for the folders in the same way. Then register both resources in the panel.

If your panel has [tenants](../users/tenancy.md), give the pictures and the folders a tenant too. Each tenant then has a library of its own.

## Choosing a file

In the form of the campaign, choose the picture with a relationship select:

```rs title="src/admin/resources/campaigns.rs"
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
```

Your team has three ways to fill it:

- Type a title in the list. `option_image_with` shows the picture before each title.
- Open the library in a window with `table_select`, and use its search and its folder filter.
- Upload a picture with `create_option_form`. A window opens with the form of the library, and the select chooses the picture after the save.

The window and the form follow the library's policy. Someone who may not add pictures doesn't see the option to create one.

To check your library, create a campaign and upload a picture from its form. Open the library, and delete the picture. The delete is refused, because the campaign uses it.
