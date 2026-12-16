// Package admin holds the samples of the Go edition's page "TextInput"
// (docs/go/forms/text-input.md) that a panel's package holds.
package admin

//#region forms/text-input/1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Customers is the people who buy from the shop, whose form writes each
// one's name, email address, phone number and country.
func Customers() *halogen.Resource[models.Customer, models.User] {
	return panels.NewResource[models.Customer]().
		Policy(halogen.Policy[models.Customer, models.User]{
			ViewAny: policies.ViewAnyCustomers,
			Create:  policies.CreateCustomer,
			Update:  policies.UpdateCustomer,
			Delete:  policies.DeleteCustomer,
		}).
		Form(func(c *models.Customer) *form.Form {
			return form.New(
				form.NewTextInput(&c.Name).Required().MaxLength(255),
				form.NewTextInput(&c.Email).Email().Required().Unique(),
				form.NewTextInput(&c.Phone).Tel().MaxLength(32).Copyable(),
				form.NewTextInput(&c.Country).Required().MaxLength(100),
			)
		}).
		Table(func(c *models.Customer) *table.Table {
			return table.New(table.NewTextColumn(&c.Name).Searchable())
		})
}

//#endregion forms/text-input/1

//#region forms/text-input/3

// EmailForm takes the customer's email address, unique among the customers.
func EmailForm(c *models.Customer) *form.Form {
	return form.New(form.NewTextInput(&c.Email).Email().Required().Unique())
}

//#endregion forms/text-input/3

//#region forms/text-input/4

// PhoneForm takes the customer's phone number on a telephone keypad.
func PhoneForm(c *models.Customer) *form.Form {
	return form.New(form.NewTextInput(&c.Phone).Tel().MaxLength(32))
}

//#endregion forms/text-input/4

//#region forms/text-input/19

// EmailIconForm shows an envelope before the customer's email address.
func EmailIconForm(c *models.Customer) *form.Form {
	return form.New(form.NewTextInput(&c.Email).Email().PrefixIcon(schema.IconMail))
}

//#endregion forms/text-input/19

//#region forms/text-input/20

// CountryIconForm shows a globe after the customer's country.
func CountryIconForm(c *models.Customer) *form.Form {
	return form.New(form.NewTextInput(&c.Country).SuffixIcon(schema.IconGlobe))
}

//#endregion forms/text-input/20

//#region forms/text-input/21

// CopyablePhoneForm adds a button that copies the customer's phone number.
func CopyablePhoneForm(c *models.Customer) *form.Form {
	return form.New(form.NewTextInput(&c.Phone).Tel().Copyable())
}

//#endregion forms/text-input/21

//#region forms/text-input/26

// SuggestedCountryForm suggests the countries the shop ships to most, and
// takes any other.
func SuggestedCountryForm(c *models.Customer) *form.Form {
	return form.New(form.NewTextInput(&c.Country).Datalist("United States", "Canada", "Mexico"))
}

//#endregion forms/text-input/26

//#region forms/text-input/27

// CapitalizedNameForm asks a touch keyboard to capitalize each word of the
// customer's name.
func CapitalizedNameForm(c *models.Customer) *form.Form {
	return form.New(form.NewTextInput(&c.Name).Autocapitalize(schema.AutocapitalizeWords))
}

//#endregion forms/text-input/27

//#region forms/text-input/28

// AutofilledCountryForm lets the browser fill the customer's country.
func AutofilledCountryForm(c *models.Customer) *form.Form {
	return form.New(form.NewTextInput(&c.Country).Autocomplete(schema.AutocompleteCountryName))
}

//#endregion forms/text-input/28

//#region forms/text-input/29

// TrimmedNameForm removes the spaces around the customer's name.
func TrimmedNameForm(c *models.Customer) *form.Form {
	return form.New(form.NewTextInput(&c.Name).Trim())
}

//#endregion forms/text-input/29

//#region forms/text-input/31

// StrippedPhoneForm keeps the digits of a phone number typed with
// punctuation.
func StrippedPhoneForm(c *models.Customer) *form.Form {
	return form.New(form.NewTextInput(&c.Phone).Tel().StripCharacters("(", ")", "-", " "))
}

//#endregion forms/text-input/31

//#region forms/text-input/34

// CountryDefaultForm starts a new customer in the United States.
func CountryDefaultForm(c *models.Customer) *form.Form {
	return form.New(form.NewTextInput(&c.Country).Default("United States"))
}

//#endregion forms/text-input/34

var panels = halogen.For[models.User]()
