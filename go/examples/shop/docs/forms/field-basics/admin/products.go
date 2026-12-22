// Package admin holds the samples of the page "Fields"
// (docs/forms/fields.md) that a panel's package holds.
package admin

import (
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

func ProductCode(p *models.Product) *form.Form {
	return form.New(
		//#region forms/field-basics/1
		form.NewTextInput(&p.SKU).Label("SKU").Required(),
		//#endregion forms/field-basics/1
	)
}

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

func CopyCode(p *models.Product) *form.Form {
	return form.New(form.NewTextInput(&p.SKU).PrefixAction(action.NewCopyClientAction("Copy SKU", &p.SKU)))
}

//#endregion forms/field-basics/30

func ShelfLabel(p *models.Product) *form.Form {
	return form.New(
		//#region forms/fields/guidance
		form.NewTextInput(&p.SKU).
			Label("SKU").
			AfterLabel(form.NewIconSlot(schema.IconStore)).
			Hint("Warehouse").
			HelperText(form.Markdown("Use the code on the **shelf label**.")),
	//#endregion forms/fields/guidance
	)
}
