package admin

import (
	"halogenhq.dev/halogen/form"

	"shop/models"
)

//#region forms/validation/lengths

// LengthsForm bounds the name and takes a two-letter country.
func LengthsForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewTextInput(&c.Name).MinLength(2).MaxLength(255),
		form.NewTextInput(&c.Country).Length(2),
	)
}

//#endregion forms/validation/lengths

//#region forms/validation/unique-in

// NotStaffForm refuses the address of a team member.
func NotStaffForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewTextInput(&c.Email).
			Email().
			UniqueIn(func(u *models.User) *string { return &u.Email }),
	)
}

//#endregion forms/validation/unique-in
