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

```go title="models/library.go"

// Folder is a folder of the library, on its own or in another one.
type Folder struct {
	ID       int64  `json:"id"`
	Name     string `json:"name"`
	ParentID *int64 `json:"parent_id"`

	Parent *Folder `json:"parent,omitzero" model:"belongs_to,foreign_key=parent_id"`
}

// Asset is a picture that many records may use.
type Asset struct {
	ID    int64  `json:"id"`
	Title string `json:"title"`
	// File is the path of the picture on the public disk.
	File     string `json:"file"`
	FolderID *int64 `json:"folder_id"`

	Folder *Folder `json:"folder,omitzero" model:"belongs_to"`
}

// Campaign is an email campaign, which opens with a picture of the library.
type Campaign struct {
	ID        int64  `json:"id"`
	Name      string `json:"name"`
	PictureID int64  `json:"picture_id"`

	Picture *Asset `json:"picture,omitzero" model:"belongs_to"`
}

```

Create the tables in a migration:

```go title="database/migrations/library.go"
import (
	"context"

	"go.laravel.com/schema"
)

// CreateLibraryTables creates the library's tables, and the campaigns that
// use its pictures.
func CreateLibraryTables(ctx context.Context) error {
	if err := schema.Create(ctx, "folders", func(table *schema.Blueprint) {
		table.ID()
		table.String("name")
		table.ForeignID("parent_id").Nullable().References("folders")
	}); err != nil {
		return err
	}
	if err := schema.Create(ctx, "assets", func(table *schema.Blueprint) {
		table.ID()
		table.String("title")
		table.String("file")
		table.ForeignID("folder_id").Nullable().Constrained()
	}); err != nil {
		return err
	}

	return schema.Create(ctx, "campaigns", func(table *schema.Blueprint) {
		table.ID()
		table.String("name")
		table.ForeignID("picture_id").References("assets")
	})
}

```

The foreign keys protect your files. The database refuses to delete a picture that a campaign uses, or a folder that still holds a picture or another folder. Your team then sees "Other records use it. Change those first."

## Adding the library

The resource of the pictures has a file upload, and a [tree select](../forms/relationship-select.md#tree-selects) for the folder. The list shows each picture, with a filter by folder:

```go title="admin/assets.go"

// Assets is the library, whose pictures many records may use.
func Assets() *halogen.Resource[models.Asset, models.User] {
	return panels.NewResource[models.Asset]().
		Policy(halogen.Policy[models.Asset, models.User]{
			ViewAny: policies.ViewAnyAssets,
			Create:  policies.CreateAsset,
			Update:  policies.UpdateAsset,
			Delete:  policies.DeleteAsset,
		}).
		NavigationLabel("Library").
		NavigationIcon(schema.IconImages).
		RecordTitleAttribute(func(a *models.Asset) *string { return &a.Title }).
		Form(func(a *models.Asset) *form.Form {
			return form.New(
				form.NewTextInput(&a.Title).Required().MaxLength(255),
				form.NewFileUpload(&a.File).Image().Disk("public").Directory("library").Required(),
				form.NewTreeSelect(&a.FolderID, &a.Folder, &a.Folder.Name, &a.Folder.ParentID).Label("Folder"),
			)
		}).
		Table(func(a *models.Asset) *table.Table {
			return table.New(
				table.NewImageColumn(&a.File).Label("Picture").Decorative().Disk("public"),
				table.NewTextColumn(&a.Title).Searchable().Sortable(),
				table.NewTextColumn(&a.Folder.Name).Label("Folder").Placeholder("No folder"),
			).Filters(
				table.NewRelationshipSelectFilter(&a.Folder, &a.Folder.Name).Label("Folder"),
			)
		})
}

```

The upload and the column name the same disk. Files on the `public` disk have public URLs, so anyone with the URL can open them.

The resource of the folders only has a name and a parent, so its form opens over the list:

```go title="admin/folders.go"

// Folders is the library's folders, which the list creates and edits in its
// modal.
func Folders() *halogen.Resource[models.Folder, models.User] {
	return panels.NewResource[models.Folder]().
		Simple().
		Policy(halogen.Policy[models.Folder, models.User]{
			ViewAny: policies.ViewAnyFolders,
			Create:  policies.CreateFolder,
			Update:  policies.UpdateFolder,
			Delete:  policies.DeleteFolder,
		}).
		NavigationIcon(schema.IconFolderTree).
		RecordTitleAttribute(func(f *models.Folder) *string { return &f.Name }).
		Form(func(f *models.Folder) *form.Form {
			return form.New(
				form.NewTextInput(&f.Name).Required().MaxLength(255),
				form.NewTreeSelect(&f.ParentID, &f.Parent, &f.Parent.Name, &f.Parent.ParentID).
					Label("Inside").
					IgnoreRecord(),
			)
		}).
		Table(func(f *models.Folder) *table.Table {
			return table.New(
				table.NewTextColumn(&f.Name).Searchable().Sortable(),
				table.NewTextColumn(&f.Parent.Name).Label("Inside").Placeholder("Top level"),
			)
		})
}

```

`IgnoreRecord` leaves the folder itself out of the tree, so that nobody puts a folder inside itself.

## Adding several pictures at once

After a photo shoot, your team may have twenty pictures to add. A [resource action](../actions/index.md#running-an-action-without-a-record) takes them all in one upload, and creates a record for each:

```go title="admin/upload_pictures.go"

// UploadPicturesInput is the pictures, and the name that each file had on
// the user's computer, by its path.
type UploadPicturesInput struct {
	Pictures []string          `json:"pictures"`
	Names    map[string]string `json:"names"`
}

// UploadPictures adds a record to the library for each picture.
type UploadPictures struct{}

// Definition asks for the pictures.
func (UploadPictures) Definition(d *action.Definition[struct{}, UploadPicturesInput]) *action.Definition[struct{}, UploadPicturesInput] {
	return d.Schema(func(in *UploadPicturesInput) []form.Component {
		return []form.Component{
			form.NewFileUpload(&in.Pictures).
				Image().
				Disk("public").
				Directory("library").
				Required().
				MaxFiles(20).
				StoreFileNamesIn(&in.Names),
			form.NewHidden(&in.Names),
		}
	})
}

// Authorize lets everyone who may add one picture add several.
func (UploadPictures) Authorize(ctx context.Context, user *models.User) error {
	return policies.CreateAsset()(ctx, user)
}

// Handle adds a record for each picture, with the name of its file as title.
func (UploadPictures) Handle(ctx context.Context, _ *models.User, input UploadPicturesInput) (*action.Result, error) {
	for _, file := range input.Pictures {
		name := input.Names[file]
		asset := models.Asset{Title: strings.TrimSuffix(name, path.Ext(name)), File: file}
		if err := model.Create(ctx, &asset); err != nil {
			return nil, err
		}
	}

	return action.Success(fmt.Sprintf("Added %d pictures.", len(input.Pictures))), nil
}

```

Each picture needs a title. `StoreFileNamesIn` keeps the name that each file had on the user's computer, so `Summer sale.png` becomes "Summer sale". The hidden field holds the names.

Add the action to the header of the list:

```go title="admin/assets.go"
assets.IndexHeaderActions(action.NewResourceAction(UploadPictures{}))
```

The button only appears for someone who may create a picture. The action asks the policy below.

## Deciding who can change a file

A change in the library reaches every record that uses the file. You may let the whole team add pictures, and only admins replace or delete them:

```go title="policies/library.go"

// ViewAnyAssets lets the whole team list the library.
func ViewAnyAssets() auth.Ability[models.User] { return everyone }

// CreateAsset lets the whole team add a picture.
func CreateAsset() auth.Ability[models.User] { return everyone }

// UpdateAsset lets an admin alone change a picture.
func UpdateAsset(*Asset) auth.Ability[models.User] { return admins }

// DeleteAsset lets an admin alone delete a picture.
func DeleteAsset(*Asset) auth.Ability[models.User] { return admins }

func everyone(context.Context, *models.User) error { return nil }

func admins(_ context.Context, user *models.User) error {
	return auth.Allow(user.Role == models.RoleAdmin)
}

```

Write a policy for the folders in the same way. Then register both resources in the panel.

If your panel has [tenants](../users/tenancy.md), give the pictures and the folders a tenant too. Each tenant then has a library of its own.

## Choosing a file

In the form of the campaign, choose the picture with a relationship select:

```go title="admin/campaigns.go"

// CampaignForm chooses the campaign's picture from the library, or adds one.
func CampaignForm(c *models.Campaign) *form.Form {
	return form.New(
		form.NewTextInput(&c.Name).Required().MaxLength(255),
		form.NewSelect(&c.PictureID).Relationship(&c.Picture, &c.Picture.Title).
			Label("Picture").
			Required().
			Searchable().
			OptionImageFunc(func(a *models.Asset) string { return "/storage/" + a.File }).
			TableSelect().
			CreateOptionForm(),
	)
}

```

Your team has three ways to fill it:

- Type a title in the list. `OptionImageFunc` shows the picture before each title.
- Open the library in a window with `TableSelect`, and use its search and its folder filter.
- Upload a picture with `CreateOptionForm`. A window opens with the form of the library, and the select chooses the picture after the save.

The window and the form follow the library's policy. Someone who may not add pictures doesn't see the option to create one.

To check your library, create a campaign and upload a picture from its form. Open the library, and delete the picture. The delete is refused, because the campaign uses it.
