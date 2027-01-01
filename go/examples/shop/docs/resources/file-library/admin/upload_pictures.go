package admin

import (
	"context"
	"fmt"
	"path"
	"strings"

	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"

	"shop/docs/resources/file-library/models"
	"shop/docs/resources/file-library/policies"
)

//#region resources/file-library/upload-pictures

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

//#endregion resources/file-library/upload-pictures

// AssetsAtOnce is the library with a button that adds several pictures.
func AssetsAtOnce() *halogen.Resource[models.Asset, models.User] {
	assets := Assets()

	//#region resources/file-library/upload-pictures-header
	assets.IndexHeaderActions(action.NewResourceAction(UploadPictures{}))
	//#endregion resources/file-library/upload-pictures-header

	return assets
}
