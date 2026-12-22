// Package admin holds the forms/icon-picker examples for Go Shop.
package admin

import (
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

//#region forms/icon-picker/1

// ShelfIconForm picks the icon of a category in the store's menu.
func ShelfIconForm(c *models.Category) *form.Form {
	return form.New(
		form.NewIconPicker(&c.Icon).HelperText("The shelf's icon in the store's menu."),
	)
}

//#endregion forms/icon-picker/1

//#region forms/icon-picker/only

// GadgetIconForm offers four icons.
func GadgetIconForm(c *models.Category) *form.Form {
	return form.New(
		form.NewIconPicker(&c.Icon).
			Only(schema.IconHeadphones, schema.IconSpeaker, schema.IconWatch, schema.IconCamera),
	)
}

//#endregion forms/icon-picker/only

//#region forms/icon-picker/default

// PackageIconForm starts a category with a package.
func PackageIconForm(c *models.Category) *form.Form {
	return form.New(
		form.NewIconPicker(&c.Icon).Default(schema.IconPackage),
	)
}

//#endregion forms/icon-picker/default
