package admin

import (
	"halogenhq.dev/halogen/form"

	"shop/models"
)

//#region forms/field-basics/4

// InlinePhoneForm sets the phone's label beside its box.
func InlinePhoneForm(c *models.Customer) *form.Form {
	return form.New(form.NewTextInput(&c.Phone).Tel().InlineLabel())
}

//#endregion forms/field-basics/4

//#region forms/field-basics/5

// PhonePlaceholderForm shows the shape of a phone number while the box is
// empty.
func PhonePlaceholderForm(c *models.Customer) *form.Form {
	return form.New(form.NewTextInput(&c.Phone).Tel().Placeholder("+1 555 0100"))
}

//#endregion forms/field-basics/5

//#region forms/field-basics/13

// NameForm requires the customer's name.
func NameForm(c *models.Customer) *form.Form {
	return form.New(form.NewTextInput(&c.Name).Required())
}

//#endregion forms/field-basics/13

func ValidationTiming(c *models.Customer) *form.Form {
	return form.New(
		//#region forms/fields/live-validation
		form.NewTextInput(&c.Email).Email().Required().Unique().LiveValidation(),
		form.NewTextInput(&c.Phone).Tel().WithoutLiveValidation(),
	//#endregion forms/fields/live-validation
	)
}
