---
title: File Library
description: Keep pictures and files in folders, and let many records use the same one.
---

## Introduction

A [file upload](../forms/file-upload.md) belongs to one record. If twenty campaigns open with the same picture, your team uploads it twenty times and replaces it twenty times.

You may build a library instead. Each picture is a record of its own with a title and a folder, and a campaign points to it. When someone replaces the picture in the library, every campaign shows the replacement.

This page builds a library of pictures in folders, and a form that chooses from it. It uses the fields and columns that you already know, so you may change any part of it. For documents, leave out the `image` rule of the upload.

:::note
If each record should have a copy of its own, you don't need a library. The [Media Library plugin](https://halogenhq.dev/plugins/media-library) has a field that copies a file from another record.
:::

## Creating the models

You need a model for the pictures and one for the folders. A folder may be inside another folder, so it has a relationship to its own model. Here a campaign uses a picture:

::include[../../rust/examples/shop/docs/resources-data/src/file_library.rs#resources/file-library/models]{meta='title="src/models/library.rs"'}

::include[../../go/examples/shop/docs/resources/file-library/models/library.go#resources/file-library/models]{meta='title="models/library.go"'}

::include[../../php/examples/shop/docs/models/Folder.php#resources/file-library/models]{meta='title="app/Models/Folder.php"'}

::include[../../php/examples/shop/docs/models/Asset.php#resources/file-library/models]{meta='title="app/Models/Asset.php"'}

::include[../../php/examples/shop/docs/models/Campaign.php#resources/file-library/models]{meta='title="app/Models/Campaign.php"'}

Create the tables in a migration:

::include[../../rust/examples/shop/docs/resources-data/tests/library/2026_12_27_000001_create_library_tables.rs#resources/file-library/migration]{meta='title="database/migrations/2026_12_27_000001_create_library_tables.rs"'}

::include[../../go/examples/shop/docs/resources/file-library/migrations/library.go#resources/file-library/migration]{meta='title="database/migrations/library.go"'}

::include[../../php/examples/shop/docs/database/migrations/2026_12_27_000001_create_library_tables.php#resources/file-library/migration]{meta='title="database/migrations/2026_12_27_000001_create_library_tables.php"'}

The foreign keys protect your files. The database refuses to delete a picture that a campaign uses, or a folder that still holds a picture or another folder. Your team then sees "Other records use it. Change those first."

## Adding the library

The resource of the pictures has a file upload, and a [tree select](../forms/relationship-select.md#tree-selects) for the folder. The list shows each picture, with a filter by folder:

::include[../../rust/examples/shop/docs/resources-data/src/file_library.rs#resources/file-library/assets]{meta='title="src/admin/resources/assets.rs"'}

::include[../../go/examples/shop/docs/resources/file-library/admin/assets.go#resources/file-library/assets]{meta='title="admin/assets.go"'}

::include[../../php/examples/shop/docs/app/Library/AssetResource.php#resources/file-library/assets]{meta='title="app/Admin/AssetResource.php"'}

The upload and the column name the same disk. Files on the `public` disk have public URLs, so anyone with the URL can open them.

The resource of the folders only has a name and a parent, so its form opens over the list:

::include[../../rust/examples/shop/docs/resources-data/src/file_library.rs#resources/file-library/folders]{meta='title="src/admin/resources/folders.rs"'}

::include[../../go/examples/shop/docs/resources/file-library/admin/folders.go#resources/file-library/folders]{meta='title="admin/folders.go"'}

::include[../../php/examples/shop/docs/app/Library/FolderResource.php#resources/file-library/folders]{meta='title="app/Admin/FolderResource.php"'}

:rust[`ignore_record`]:go[`IgnoreRecord`]:php[`ignoreRecord`] leaves the folder itself out of the tree, so that nobody puts a folder inside itself.

## Adding several pictures at once

After a photo shoot, your team may have twenty pictures to add. A [resource action](../actions/index.md#running-an-action-without-a-record) takes them all in one upload, and creates a record for each:

::include[../../rust/examples/shop/docs/resources-data/src/file_library.rs#resources/file-library/upload-pictures]{meta='title="src/admin/actions/upload_pictures.rs"'}

::include[../../go/examples/shop/docs/resources/file-library/admin/upload_pictures.go#resources/file-library/upload-pictures]{meta='title="admin/upload_pictures.go"'}

::include[../../php/examples/shop/docs/app/Library/UploadPicturesInput.php#resources/file-library/upload-pictures]{meta='title="app/Admin/Actions/UploadPicturesInput.php"'}

::include[../../php/examples/shop/docs/app/Library/UploadPictures.php#resources/file-library/upload-pictures]{meta='title="app/Admin/Actions/UploadPictures.php"'}

Each picture needs a title. :rust[`store_file_names_in`]:go[`StoreFileNamesIn`]:php[`storeFileNamesIn`] keeps the name that each file had on the user's computer, so `Summer sale.png` becomes "Summer sale". The hidden field holds the names.

Add the action to the header of the list:

::include[../../rust/examples/shop/docs/resources-data/src/file_library.rs#resources/file-library/upload-pictures-header]{meta='title="src/admin/resources/assets.rs"'}

::include[../../go/examples/shop/docs/resources/file-library/admin/upload_pictures.go#resources/file-library/upload-pictures-header]{meta='title="admin/assets.go"'}

::include[../../php/examples/shop/docs/app/Library/AtOnce/AssetResource.php#resources/file-library/upload-pictures-header]{meta='title="app/Admin/AssetResource.php"'}

The button only appears for someone who may create a picture. :rust[The action asks the policy below.]:go[The action asks the policy below.]:php[The action asks the `create` ability of the policy below.]

## Deciding who can change a file

A change in the library reaches every record that uses the file. You may let the whole team add pictures, and only admins replace or delete them:

::include[../../rust/examples/shop/docs/resources-data/src/file_library.rs#resources/file-library/policy]{meta='title="src/policies/asset_policy.rs"'}

::include[../../go/examples/shop/docs/resources/file-library/policies/library.go#resources/file-library/policy]{meta='title="policies/library.go"'}

::include[../../php/examples/shop/docs/app/Library/AssetPolicy.php#resources/file-library/policy]{meta='title="app/Policies/AssetPolicy.php"'}

Write a policy for the folders in the same way. Then register both resources in the panel.

If your panel has [tenants](../users/tenancy.md), give the pictures and the folders a tenant too. Each tenant then has a library of its own.

## Choosing a file

In the form of the campaign, choose the picture with a relationship select:

::include[../../rust/examples/shop/docs/resources-data/src/file_library.rs#resources/file-library/choose]{meta='title="src/admin/resources/campaigns.rs"'}

::include[../../go/examples/shop/docs/resources/file-library/admin/campaigns.go#resources/file-library/choose]{meta='title="admin/campaigns.go"'}

::include[../../php/examples/shop/docs/app/Library/CampaignResource.php#resources/file-library/choose]{meta='title="app/Admin/CampaignResource.php"'}

Your team has three ways to fill it:

- Type a title in the list. :rust[`option_image_with`]:go[`OptionImageFunc`]:php[`optionImageUsing`] shows the picture before each title.
- Open the library in a window with :rust[`table_select`]:go[`TableSelect`]:php[`tableSelect`], and use its search and its folder filter.
- Upload a picture with :rust[`create_option_form`]:go[`CreateOptionForm`]:php[`createOptionForm`]. A window opens with the form of the library, and the select chooses the picture after the save.

The window and the form follow the library's policy. Someone who may not add pictures doesn't see the option to create one.

To check your library, create a campaign and upload a picture from its form. Open the library, and delete the picture. The delete is refused, because the campaign uses it.
