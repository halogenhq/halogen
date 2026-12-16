package admin

import (
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

//#region forms/repeater/7

// AddressTableForm shows a customer's addresses as the rows of a table.
func AddressTableForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewRepeater(&c.Addresses).
			Schema(addressFields).
			Table(
				form.NewTableColumn("Label"),
				form.NewTableColumn("Street"),
				form.NewTableColumn("City"),
				form.NewTableColumn("Country"),
			),
	)
}

func addressFields(a *models.Address) []form.Component {
	return []form.Component{
		form.NewTextInput(&a.Label),
		form.NewTextInput(&a.Street),
		form.NewTextInput(&a.City),
		form.NewTextInput(&a.Country),
	}
}

//#endregion forms/repeater/7

//#region forms/repeater/8

// AddressGridForm shows two addresses side by side where they fit.
func AddressGridForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewRepeater(&c.Addresses).
			Schema(addressFields).
			ItemLabel(func(a *models.Address) *string { return &a.Label }).
			Grid(2),
	)
}

//#endregion forms/repeater/8

//#region forms/repeater/9

// StreetsForm asks for the street of each address alone.
func StreetsForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewRepeater(&c.Addresses).Simple(func(a *models.Address) form.Component {
			return form.NewTextInput(&a.Street).Required()
		}),
	)
}

//#endregion forms/repeater/9

//#region forms/repeater/10

// CompactAddressesForm fits more addresses on the page.
func CompactAddressesForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewRepeater(&c.Addresses).
			Schema(addressFields).
			ItemLabel(func(a *models.Address) *string { return &a.Label }).
			Compact(),
	)
}

//#endregion forms/repeater/10

//#region forms/repeater/11

// LabelledAddressesForm heads each address with what the customer calls it.
func LabelledAddressesForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewRepeater(&c.Addresses).
			Schema(addressFields).
			ItemLabel(func(a *models.Address) *string { return &a.Label }),
	)
}

//#endregion forms/repeater/11

//#region forms/repeater/12

// NumberedAddressesForm heads the first address 1. Home.
func NumberedAddressesForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewRepeater(&c.Addresses).
			Schema(addressFields).
			ItemLabel(func(a *models.Address) *string { return &a.Label }).
			ItemNumbers(),
	)
}

//#endregion forms/repeater/12

//#region forms/repeater/13

// LongStreetsForm heads each address with its whole street.
func LongStreetsForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewRepeater(&c.Addresses).
			Schema(addressFields).
			ItemLabel(func(a *models.Address) *string { return &a.Street }).
			WithoutItemLabelTruncation(),
	)
}

//#endregion forms/repeater/13

//#region forms/repeater/14

// AddAddressForm names what the button adds.
func AddAddressForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewRepeater(&c.Addresses).
			Schema(addressFields).
			ItemLabel(func(a *models.Address) *string { return &a.Label }).
			AddActionLabel("Add address"),
	)
}

//#endregion forms/repeater/14

//#region forms/repeater/15

// AddAtTheEndForm puts the button under the end of the list.
func AddAtTheEndForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewRepeater(&c.Addresses).
			Schema(addressFields).
			ItemLabel(func(a *models.Address) *string { return &a.Label }).
			AddActionAlignment(schema.AlignmentEnd),
	)
}

//#endregion forms/repeater/15

//#region forms/repeater/16

// InsertAddressForm adds an address between two others.
func InsertAddressForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewRepeater(&c.Addresses).
			Schema(addressFields).
			ItemLabel(func(a *models.Address) *string { return &a.Label }).
			AddBetween(),
	)
}

//#endregion forms/repeater/16

//#region forms/repeater/17

// TwoAddressesForm holds two addresses at most.
func TwoAddressesForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewRepeater(&c.Addresses).
			Schema(addressFields).
			ItemLabel(func(a *models.Address) *string { return &a.Label }).
			MaxItems(2),
	)
}

//#endregion forms/repeater/17

//#region forms/repeater/19

// CopyAddressForm starts an address from a copy of another.
func CopyAddressForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewRepeater(&c.Addresses).
			Schema(addressFields).
			ItemLabel(func(a *models.Address) *string { return &a.Label }).
			Cloneable(),
	)
}

//#endregion forms/repeater/19

//#region forms/repeater/20

// CollapsibleAddressesForm folds an address under its heading.
func CollapsibleAddressesForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewRepeater(&c.Addresses).
			Schema(addressFields).
			ItemLabel(func(a *models.Address) *string { return &a.Label }).
			Collapsible(),
	)
}

//#endregion forms/repeater/20

//#region forms/repeater/21

// CollapsedAddressesForm starts with the headings alone.
func CollapsedAddressesForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewRepeater(&c.Addresses).
			Schema(addressFields).
			ItemLabel(func(a *models.Address) *string { return &a.Label }).
			Collapsed(),
	)
}

//#endregion forms/repeater/21

//#region forms/repeater/22

// KnownAddressesForm changes the addresses that the customer has.
func KnownAddressesForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewRepeater(&c.Addresses).
			Schema(addressFields).
			ItemLabel(func(a *models.Address) *string { return &a.Label }).
			WithoutAdding(),
	)
}

//#endregion forms/repeater/22

//#region forms/repeater/23

// KeptAddressesForm offers no way to delete an address.
func KeptAddressesForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewRepeater(&c.Addresses).
			Schema(addressFields).
			ItemLabel(func(a *models.Address) *string { return &a.Label }).
			WithoutDeleting(),
	)
}

//#endregion forms/repeater/23

//#region forms/repeater/24

// ConfirmedDeletionForm asks before an address goes.
func ConfirmedDeletionForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewRepeater(&c.Addresses).
			Schema(addressFields).
			ItemLabel(func(a *models.Address) *string { return &a.Label }).
			RequiresDeleteConfirmation(),
	)
}

//#endregion forms/repeater/24

//#region forms/repeater/25

// CopyStreetForm copies an address's street to the clipboard.
func CopyStreetForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewRepeater(&c.Addresses).
			Schema(addressFields).
			ItemLabel(func(a *models.Address) *string { return &a.Label }).
			ExtraItemActions(func(a *models.Address) []form.Action {
				return []form.Action{action.NewCopyClientAction("Copy street", &a.Street)}
			}),
	)
}

//#endregion forms/repeater/25

//#region forms/repeater/26

// SettledOrderForm keeps the addresses in the order they were added.
func SettledOrderForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewRepeater(&c.Addresses).
			Schema(addressFields).
			ItemLabel(func(a *models.Address) *string { return &a.Label }).
			WithoutReordering(),
	)
}

//#endregion forms/repeater/26

//#region forms/repeater/27

// MovableAddressesForm moves an address with buttons too.
func MovableAddressesForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewRepeater(&c.Addresses).
			Schema(addressFields).
			ItemLabel(func(a *models.Address) *string { return &a.Label }).
			ReorderableWithButtons(),
	)
}

//#endregion forms/repeater/27
