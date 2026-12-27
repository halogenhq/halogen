// Package admin holds the resources of the page "Building a File Library"
// (docs/resources/file-library.md).
package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/docs/resources/file-library/models"
	"shop/docs/resources/file-library/policies"
)

var panels = halogen.For[models.User]()

// Campaigns chooses each campaign's picture from the library.
func Campaigns() *halogen.Resource[models.Campaign, models.User] {
	return panels.NewResource[models.Campaign]().
		Policy(halogen.Policy[models.Campaign, models.User]{
			ViewAny: policies.ViewAnyCampaigns,
			Create:  policies.CreateCampaign,
			Update:  policies.UpdateCampaign,
			Delete:  policies.DeleteCampaign,
		}).
		RecordTitleAttribute(func(c *models.Campaign) *string { return &c.Name }).
		Form(CampaignForm).
		Table(func(c *models.Campaign) *table.Table { return table.New(table.NewTextColumn(&c.Name)) })
}

//#region resources/file-library/choose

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

//#endregion resources/file-library/choose
