package admin

import (
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

//#region tables/editable-cells/text-input-column-4

// Email edits a customer's address.
func Email(c *models.Customer) *table.TextInputColumn {
	return table.NewTextInputColumn(&c.Email).Email()
}

//#endregion tables/editable-cells/text-input-column-4

//#region tables/editable-cells/text-input-column-5

// Phone edits a customer's number, which not every customer leaves.
func Phone(c *models.Customer) *table.TextInputColumn {
	return table.NewTextInputColumn(&c.Phone).
		InputMode(schema.InputModeTel).
		Placeholder("No phone")
}

//#endregion tables/editable-cells/text-input-column-5

//#region tables/editable-cells/text-input-column-8

// EmailWithIcon ends each address in a gray envelope.
func EmailWithIcon(c *models.Customer) *table.TextInputColumn {
	return table.NewTextInputColumn(&c.Email).
		Email().
		SuffixIcon(schema.IconMail).
		SuffixIconColor(schema.ColorGray)
}

//#endregion tables/editable-cells/text-input-column-8

//#region tables/editable-cells/text-input-column-prefix-icon

// PhoneWithIcon starts each number with a phone in the primary color.
func PhoneWithIcon(c *models.Customer) *table.TextInputColumn {
	return table.NewTextInputColumn(&c.Phone).
		PrefixIcon(schema.IconPhone).
		PrefixIconColor(schema.ColorPrimary)
}

//#endregion tables/editable-cells/text-input-column-prefix-icon
