// Package admin holds the samples of the page "Relationship Select"
// (docs/forms/relationship-select.md).
package admin

import (
	"context"
	"fmt"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/form"

	"shop/models"
)

//#region forms/relationship-select/1

// CustomerForm chooses the order's customer by name.
func CustomerForm(o *models.Order) *form.Form {
	return form.New(
		form.NewSelect(&o.CustomerID).Relationship(&o.Customer, &o.Customer.Name).
			Label("Customer").
			Required(),
	)
}

//#endregion forms/relationship-select/1

//#region forms/relationship-select/6

// PhoneOrderForm offers Canadian customers alone, since the phone line
// serves Canada.
func PhoneOrderForm(o *models.Order) *form.Form {
	return form.New(
		form.NewSelect(&o.CustomerID).Relationship(&o.Customer, &o.Customer.Name).
			Required().
			Scope(func(query *model.Builder[models.Customer]) *model.Builder[models.Customer] {
				return query.WhereEq("country", "Canada")
			}),
	)
}

//#endregion forms/relationship-select/6

//#region forms/relationship-select/7

// CustomerByEmailForm finds a customer by name or email.
func CustomerByEmailForm(o *models.Order) *form.Form {
	return form.New(
		form.NewSelect(&o.CustomerID).Relationship(&o.Customer, &o.Customer.Name).
			Required().
			SearchableColumns(func(c *models.Customer) []any { return []any{&c.Name, &c.Email} }),
	)
}

//#endregion forms/relationship-select/7

//#region forms/relationship-select/preload

// PreloadedCustomerForm loads the first customers with the page.
func PreloadedCustomerForm(o *models.Order) *form.Form {
	return form.New(
		form.NewSelect(&o.CustomerID).Relationship(&o.Customer, &o.Customer.Name).
			Required().
			Preload(),
	)
}

//#endregion forms/relationship-select/preload

//#region forms/relationship-select/options-limit

// ShortCustomerForm loads twenty customers at a time.
func ShortCustomerForm(o *models.Order) *form.Form {
	return form.New(
		form.NewSelect(&o.CustomerID).Relationship(&o.Customer, &o.Customer.Name).
			Required().
			OptionsLimit(20),
	)
}

//#endregion forms/relationship-select/options-limit

//#region forms/relationship-select/8

// LabelledCustomerForm tells two customers of one name apart.
func LabelledCustomerForm(o *models.Order) *form.Form {
	return form.New(
		form.NewSelect(&o.CustomerID).Relationship(&o.Customer, &o.Customer.Name).
			Label("Customer").
			Required().
			OptionLabelFunc(func(_ context.Context, c *models.Customer) string {
				return fmt.Sprintf("%s (%s)", c.Name, c.Email)
			}),
	)
}

//#endregion forms/relationship-select/8

//#region forms/relationship-select/9

// DescribedCustomerForm shows each customer's email under their name.
func DescribedCustomerForm(o *models.Order) *form.Form {
	return form.New(
		form.NewSelect(&o.CustomerID).Relationship(&o.Customer, &o.Customer.Name).
			Label("Customer").
			Required().
			OptionDescriptionFunc(func(_ context.Context, c *models.Customer) string { return c.Email }),
	)
}

//#endregion forms/relationship-select/9

//#region forms/relationship-select/13

// NewCallerForm creates a customer from a call, who gives a name, an email
// and a country, and the phone later.
func NewCallerForm(o *models.Order) *form.Form {
	return form.New(
		form.NewSelect(&o.CustomerID).Relationship(&o.Customer, &o.Customer.Name).
			Required().
			CreateOptionFormWith(func(c *models.Customer) *form.Form {
				return form.New(
					form.NewTextInput(&c.Name).Required().MaxLength(255),
					form.NewTextInput(&c.Email).Email().Required().Unique(),
					form.NewTextInput(&c.Country).Required().MaxLength(100),
				)
			}),
	)
}

//#endregion forms/relationship-select/13

//#region forms/relationship-select/14

// EditedCustomerForm creates a customer, and edits the chosen one.
func EditedCustomerForm(o *models.Order) *form.Form {
	return form.New(
		form.NewSelect(&o.CustomerID).Relationship(&o.Customer, &o.Customer.Name).
			Label("Customer").
			Required().
			CreateOptionForm().
			EditOptionForm(),
	)
}

//#endregion forms/relationship-select/14

//#region forms/relationship-select/15

// CustomerTableForm chooses the customer from the customers' table too.
func CustomerTableForm(o *models.Order) *form.Form {
	return form.New(
		form.NewSelect(&o.CustomerID).Relationship(&o.Customer, &o.Customer.Name).
			Label("Customer").
			Required().
			TableSelect(),
	)
}

//#endregion forms/relationship-select/15
