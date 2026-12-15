// Package admin holds the samples of the Go edition's page "Field basics"
// (docs/go/forms/field-basics.md) that a panel's package holds.
package admin

//#region forms/field-basics/1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products is the catalog, whose form names each product, gives it the code
// on the warehouse's shelf label and counts its stock.
func Products() *halogen.Resource[models.Product, models.User] {
	return halogen.NewResource[models.Product, models.User]().
		Policy(halogen.Policy[models.Product, models.User]{
			ViewAny: policies.ViewAnyProducts,
			Create:  policies.CreateProduct,
			Update:  policies.UpdateProduct,
			Delete:  policies.DeleteProduct,
		}).
		RecordTitleAttribute(func(p *models.Product) *string { return &p.Name }).
		Form(func(p *models.Product) *form.Form {
			return form.New(
				form.NewTextInput(&p.Name).
					Required().
					MaxLength(255).
					Autofocus().
					Hint("Shown on the store").
					HintIcon(schema.IconStore).
					HintColor(schema.ColorInfo),
				form.NewTextInput(&p.SKU).
					Label("SKU").
					Placeholder("AUD-HP-001").
					HelperText("The code on the warehouse's shelf label.").
					Required().
					MaxLength(32).
					BelowContent(form.NewCharacterCountSlot()),
				form.NewTextInput(&p.Stock).
					Default(0).
					Suffix("units").
					ColumnSpan(1),
			)
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(table.NewTextColumn(&p.Name).Searchable())
		})
}

//#endregion forms/field-basics/1

//#region forms/field-basics/3

// NameSectionForm names the product in a section headed Product name, whose
// heading labels the field for the eye.
func NameSectionForm(p *models.Product) *form.Form {
	return form.New(
		form.NewSection("Product name").Schema(form.NewTextInput(&p.Name).HiddenLabel()),
	)
}

//#endregion forms/field-basics/3

//#region forms/field-basics/6

// StockHelpForm says under the stock when the warehouse reorders.
func StockHelpForm(p *models.Product) *form.Form {
	return form.New(form.NewTextInput(&p.Stock).HelperText("Reordered below 10 units."))
}

//#endregion forms/field-basics/6

//#region forms/field-basics/9

// PriceHintForm warns, beside the price's label, that it includes tax.
func PriceHintForm(p *models.Product) *form.Form {
	return form.New(form.NewTextInput(&p.Price).Hint("Includes tax").HintColor(schema.ColorWarning))
}

//#endregion forms/field-basics/9

//#region forms/field-basics/11

// PublicNameForm marks the product's name as what the store shows.
func PublicNameForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.Name).AfterLabel(
			form.NewTextSlot("Public").
				PrefixIcon(schema.IconGlobe).
				Color(schema.ColorGray),
		),
	)
}

//#endregion forms/field-basics/11

//#region forms/field-basics/12

// SKUCountForm counts the SKU's characters against its limit.
func SKUCountForm(p *models.Product) *form.Form {
	return form.New(form.NewTextInput(&p.SKU).MaxLength(32).BelowContent(form.NewCharacterCountSlot()))
}

//#endregion forms/field-basics/12

//#region forms/field-basics/17

// DraftStatusForm starts a new product as a draft.
func DraftStatusForm(p *models.Product) *form.Form {
	return form.New(
		form.NewSelect(&p.Status).
			EnumOptions(models.ProductStatuses...).
			Default(models.ProductStatusDraft),
	)
}

//#endregion forms/field-basics/17

//#region forms/field-basics/21

// DisabledSKUForm shows the SKU without letting anyone change it.
func DisabledSKUForm(p *models.Product) *form.Form {
	return form.New(form.NewTextInput(&p.SKU).Disabled())
}

//#endregion forms/field-basics/21

//#region forms/field-basics/24

// FocusedNameForm puts the cursor in the product's name as the page opens.
func FocusedNameForm(p *models.Product) *form.Form {
	return form.New(form.NewTextInput(&p.Name).Required().Autofocus())
}

//#endregion forms/field-basics/24

//#region forms/field-basics/30

// GeneratedSlugForm offers a link beside the slug's label that fills it
// from the product's name.
func GeneratedSlugForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.Slug).HintAction(
			action.NewSetClientAction("Generate from name", &p.Slug, &p.Name, schema.DeriveTransformSlug),
		),
	)
}

//#endregion forms/field-basics/30
