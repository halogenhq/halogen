// Package admin holds the samples of the page "Validation"
// (docs/forms/validation.md) that a panel's package holds.
package admin

import (
	"go.laravel.com/model"
	"go.laravel.com/validation/rule"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

//#region forms/validation/required-unless

// CostForm needs the cost of a product once it leaves the drafts.
func CostForm(p *models.Product) *form.Form {
	return form.New(
		form.NewSelect(&p.Status).EnumOptions(models.ProductStatuses...),
		form.NewTextInput(&p.Cost).Prefix("$").RequiredUnless(&p.Status, models.ProductStatusDraft),
	)
}

//#endregion forms/validation/required-unless

//#region forms/validation/required-with

// SaleForm needs the end of a sale that has a price.
func SaleForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.SalePrice).Prefix("$"),
		form.NewDateTimePicker(&p.SaleEndsAt).RequiredWith(&p.SalePrice),
	)
}

//#endregion forms/validation/required-with

//#region forms/validation/required-without

// FindableForm needs the keywords of a product without a description.
func FindableForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextarea(&p.Description),
		form.NewTextInput(&p.Keywords).RequiredWithout(&p.Description),
	)
}

//#endregion forms/validation/required-without

//#region forms/validation/prohibited-unless

// ActiveSaleForm takes the sale price of an active product alone.
func ActiveSaleForm(p *models.Product) *form.Form {
	return form.New(
		form.NewSelect(&p.Status).EnumOptions(models.ProductStatuses...),
		form.NewTextInput(&p.SalePrice).Prefix("$").ProhibitedUnless(&p.Status, models.ProductStatusActive),
	)
}

//#endregion forms/validation/prohibited-unless

//#region forms/validation/different

// KeywordsForm refuses keywords that only repeat the name.
func KeywordsForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.Name),
		form.NewTextInput(&p.Keywords).Different(&p.Name),
	)
}

//#endregion forms/validation/different

//#region forms/validation/characters

// PlainSKUForm keeps the SKU to letters, digits, dashes and underscores.
func PlainSKUForm(p *models.Product) *form.Form {
	return form.New(form.NewTextInput(&p.SKU).Label("SKU").AlphaDash())
}

//#endregion forms/validation/characters

//#region forms/validation/pattern

// PatternSKUForm takes an SKU such as AUD-1001.
func PatternSKUForm(p *models.Product) *form.Form {
	return form.New(form.NewTextInput(&p.SKU).Label("SKU").Regex(`^[A-Z]{3}-\d{4}$`))
}

//#endregion forms/validation/pattern

//#region forms/validation/slug

const slugPattern = `^[\p{Ll}\p{Lm}\p{Lo}\p{M}\p{N}]+(?:-[\p{Ll}\p{Lm}\p{Lo}\p{M}\p{N}]+)*$`

// SlugForm fills the slug from the name and checks its shape.
func SlugForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.Name).Required(),
		form.NewTextInput(&p.Slug).
			DeriveFrom(&p.Name, schema.DeriveTransformSlug).
			Required().
			Regex(slugPattern).
			Unique(),
	)
}

//#endregion forms/validation/slug

//#region forms/validation/affixes

// DepartmentSKUForm takes the SKUs of two departments.
func DepartmentSKUForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.SKU).
			Label("SKU").
			StartsWith("AUD-", "OUT-").
			DoesntEndWith("-TEST"),
	)
}

//#endregion forms/validation/affixes

//#region forms/validation/unique

// UniqueSKUForm refuses the SKU of another product.
func UniqueSKUForm(p *models.Product) *form.Form {
	return form.New(form.NewTextInput(&p.SKU).Label("SKU").Required().Unique())
}

//#endregion forms/validation/unique

//#region forms/validation/unique-outside-trash

// ReusedSKUForm refuses the SKU of another product, but for those in the
// trash.
func ReusedSKUForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.SKU).
			Label("SKU").
			Required().
			UniqueWhere(func(query *model.Builder[models.Product]) *model.Builder[models.Product] {
				return query.WhereNull("deleted_at")
			}),
	)
}

//#endregion forms/validation/unique-outside-trash

//#region forms/validation/5

// UppercaseSKUForm requires an SKU in capitals.
func UppercaseSKUForm(p *models.Product) *form.Form {
	return form.New(form.NewTextInput(&p.SKU).Rules(rule.Uppercase))
}

//#endregion forms/validation/5

//#region forms/validation/length-message

// StockCodeForm words the error of an SKU too long for the labels.
func StockCodeForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.SKU).
			MaxLength(32).
			ValidationAttribute("stock code").
			ValidationMessage(form.RuleKindMaxLength, "Keep the :attribute within :max characters."),
	)
}

//#endregion forms/validation/length-message

//#region forms/validation/8

// LiveSKUForm checks the SKU as the user leaves the field.
func LiveSKUForm(p *models.Product) *form.Form {
	return form.New(form.NewTextInput(&p.SKU).Label("SKU").Required().Unique().LiveValidation())
}

//#endregion forms/validation/8
