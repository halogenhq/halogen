// Package admin holds the samples of the page "Repeater"
// (docs/forms/repeater.md).
package admin

import (
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

//#region forms/repeater/1

// AddressesForm writes the addresses that a customer ships to.
func AddressesForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewRepeater(&c.Addresses).Schema(addressFields),
	)
}

func addressFields(a *models.Address) []form.Component {
	return []form.Component{
		form.NewTextInput(&a.Label).Required(),
		form.NewTextInput(&a.Street).Required(),
		form.NewTextInput(&a.City).Required(),
		form.NewTextInput(&a.Country).Required(),
	}
}

//#endregion forms/repeater/1

// TwoColumnAddressesForm puts two fields of an address in a row.
func TwoColumnAddressesForm(c *models.Customer) *form.Form {
	return form.New(
		//#region forms/repeater/columns
		form.NewRepeater(&c.Addresses).
			Schema(addressFields).
			Columns(2),
		//#endregion forms/repeater/columns
	)
}

// AddressGridForm shows two addresses side by side where they fit.
func AddressGridForm(c *models.Customer) *form.Form {
	return form.New(
		//#region forms/repeater/8
		form.NewRepeater(&c.Addresses).
			Schema(addressFields).
			ItemLabel(func(a *models.Address) *string { return &a.Label }).
			Grid(2),
		//#endregion forms/repeater/8
	)
}

// CompactAddressesForm fits more addresses on the page.
func CompactAddressesForm(c *models.Customer) *form.Form {
	return form.New(
		//#region forms/repeater/10
		form.NewRepeater(&c.Addresses).
			Schema(addressFields).
			ItemLabel(func(a *models.Address) *string { return &a.Label }).
			Compact(),
		//#endregion forms/repeater/10
	)
}

// LabelledAddressesForm heads each address with what the customer calls it.
func LabelledAddressesForm(c *models.Customer) *form.Form {
	return form.New(
		//#region forms/repeater/11
		form.NewRepeater(&c.Addresses).
			Schema(addressFields).
			ItemLabel(func(a *models.Address) *string { return &a.Label }),
		//#endregion forms/repeater/11
	)
}

// NumberedAddressesForm heads the first address 1. Home.
func NumberedAddressesForm(c *models.Customer) *form.Form {
	return form.New(
		//#region forms/repeater/12
		form.NewRepeater(&c.Addresses).
			Schema(addressFields).
			ItemLabel(func(a *models.Address) *string { return &a.Label }).
			ItemNumbers(),
		//#endregion forms/repeater/12
	)
}

// LongStreetsForm heads each address with its whole street.
func LongStreetsForm(c *models.Customer) *form.Form {
	return form.New(
		//#region forms/repeater/13
		form.NewRepeater(&c.Addresses).
			Schema(addressFields).
			ItemLabel(func(a *models.Address) *string { return &a.Street }).
			WithoutItemLabelTruncation(),
		//#endregion forms/repeater/13
	)
}

// AddAddressForm names what the button adds, and centers it.
func AddAddressForm(c *models.Customer) *form.Form {
	return form.New(
		//#region forms/repeater/14
		form.NewRepeater(&c.Addresses).
			Schema(addressFields).
			ItemLabel(func(a *models.Address) *string { return &a.Label }).
			AddActionLabel("Add address").
			AddActionAlignment(schema.AlignmentCenter),
		//#endregion forms/repeater/14
	)
}

// InsertAddressForm adds an address between two others.
func InsertAddressForm(c *models.Customer) *form.Form {
	return form.New(
		//#region forms/repeater/16
		form.NewRepeater(&c.Addresses).
			Schema(addressFields).
			ItemLabel(func(a *models.Address) *string { return &a.Label }).
			AddBetween(),
		//#endregion forms/repeater/16
	)
}

// OneOrTwoAddressesForm holds one or two addresses.
func OneOrTwoAddressesForm(c *models.Customer) *form.Form {
	return form.New(
		//#region forms/repeater/17
		form.NewRepeater(&c.Addresses).
			Schema(addressFields).
			ItemLabel(func(a *models.Address) *string { return &a.Label }).
			MinItems(1).
			MaxItems(2),
		//#endregion forms/repeater/17
	)
}

// TwoEmptyAddressesForm starts a new customer with two addresses to fill.
func TwoEmptyAddressesForm(c *models.Customer) *form.Form {
	return form.New(
		//#region forms/repeater/default-items
		form.NewRepeater(&c.Addresses).
			Schema(addressFields).
			ItemLabel(func(a *models.Address) *string { return &a.Label }).
			DefaultItems(2),
		//#endregion forms/repeater/default-items
	)
}

// ManyAddressesForm takes a request of up to 1,000 addresses.
func ManyAddressesForm(c *models.Customer) *form.Form {
	return form.New(
		//#region forms/repeater/processing
		form.NewRepeater(&c.Addresses).
			Schema(addressFields).
			ItemLabel(func(a *models.Address) *string { return &a.Label }).
			MaxItemsForProcessing(1_000),
		//#endregion forms/repeater/processing
	)
}

// CopyAddressForm starts an address from a copy of another.
func CopyAddressForm(c *models.Customer) *form.Form {
	return form.New(
		//#region forms/repeater/19
		form.NewRepeater(&c.Addresses).
			Schema(addressFields).
			ItemLabel(func(a *models.Address) *string { return &a.Label }).
			Cloneable(),
		//#endregion forms/repeater/19
	)
}

// CollapsibleAddressesForm folds an address under its heading.
func CollapsibleAddressesForm(c *models.Customer) *form.Form {
	return form.New(
		//#region forms/repeater/20
		form.NewRepeater(&c.Addresses).
			Schema(addressFields).
			ItemLabel(func(a *models.Address) *string { return &a.Label }).
			Collapsible(),
		//#endregion forms/repeater/20
	)
}

// CollapsedAddressesForm starts with the headings alone.
func CollapsedAddressesForm(c *models.Customer) *form.Form {
	return form.New(
		//#region forms/repeater/21
		form.NewRepeater(&c.Addresses).
			Schema(addressFields).
			ItemLabel(func(a *models.Address) *string { return &a.Label }).
			Collapsed(),
		//#endregion forms/repeater/21
	)
}

// KnownAddressesForm changes the addresses that the customer has.
func KnownAddressesForm(c *models.Customer) *form.Form {
	return form.New(
		//#region forms/repeater/22
		form.NewRepeater(&c.Addresses).
			Schema(addressFields).
			ItemLabel(func(a *models.Address) *string { return &a.Label }).
			WithoutAdding().
			WithoutDeleting(),
		//#endregion forms/repeater/22
	)
}

// ConfirmedDeletionForm asks before an address goes.
func ConfirmedDeletionForm(c *models.Customer) *form.Form {
	return form.New(
		//#region forms/repeater/24
		form.NewRepeater(&c.Addresses).
			Schema(addressFields).
			ItemLabel(func(a *models.Address) *string { return &a.Label }).
			RequiresDeleteConfirmation(),
		//#endregion forms/repeater/24
	)
}

// CopyStreetForm copies an address's street to the clipboard.
func CopyStreetForm(c *models.Customer) *form.Form {
	return form.New(
		//#region forms/repeater/25
		form.NewRepeater(&c.Addresses).
			Schema(addressFields).
			ItemLabel(func(a *models.Address) *string { return &a.Label }).
			ExtraItemActions(func(a *models.Address) []form.Action {
				return []form.Action{action.NewCopyClientAction("Copy street", &a.Street)}
			}),
		//#endregion forms/repeater/25
	)
}

// SettledOrderForm keeps the addresses in the order they were added.
func SettledOrderForm(c *models.Customer) *form.Form {
	return form.New(
		//#region forms/repeater/26
		form.NewRepeater(&c.Addresses).
			Schema(addressFields).
			ItemLabel(func(a *models.Address) *string { return &a.Label }).
			WithoutReordering(),
		//#endregion forms/repeater/26
	)
}

// MovableAddressesForm moves an address with buttons too.
func MovableAddressesForm(c *models.Customer) *form.Form {
	return form.New(
		//#region forms/repeater/27
		form.NewRepeater(&c.Addresses).
			Schema(addressFields).
			ItemLabel(func(a *models.Address) *string { return &a.Label }).
			ReorderableWithButtons(),
		//#endregion forms/repeater/27
	)
}

// DistinctAddressesForm takes each label once, and one primary address at most.
func DistinctAddressesForm(c *models.Customer) *form.Form {
	return form.New(
		//#region forms/repeater/distinct
		form.NewRepeater(&c.Addresses).
			Schema(func(a *models.Address) []form.Component {
				return []form.Component{
					form.NewTextInput(&a.Label).Required().Distinct(),
					form.NewTextInput(&a.Street).Required(),
					form.NewTextInput(&a.City).Required(),
					form.NewTextInput(&a.Country).Required(),
					form.NewToggle(&a.Primary).Distinct(),
				}
			}),
		//#endregion forms/repeater/distinct
	)
}
