// Package admin holds the forms/phone-input examples for Go Shop.
package admin

import (
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

//#region forms/phone-input/1

// PhoneForm asks for a customer's phone number, in the United States
// unless they say otherwise.
func PhoneForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewPhoneInput(&c.Phone).DefaultCountry("US"),
	)
}

//#endregion forms/phone-input/1

//#region forms/phone-input/only

// DeliveryPhoneForm takes the numbers of the countries that the shop delivers to.
func DeliveryPhoneForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewPhoneInput(&c.Phone).DefaultCountry("US").Only("US", "CA", "GB"),
	)
}

//#endregion forms/phone-input/only

//#region forms/phone-input/national

// NationalPhoneForm shows a customer's number as they write it at home.
func NationalPhoneForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewPhoneInput(&c.Phone).
			DefaultCountry("US").
			Format(schema.PhoneFormatNational),
	)
}

//#endregion forms/phone-input/national

//#region forms/phone-input/autocomplete

// CustomerPhoneForm keeps the browser from filling in the number of whoever takes
// the order.
func CustomerPhoneForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewPhoneInput(&c.Phone).
			DefaultCountry("US").
			Autocomplete(schema.AutocompleteOff),
	)
}

//#endregion forms/phone-input/autocomplete
