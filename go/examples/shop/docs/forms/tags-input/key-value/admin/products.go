// Package admin holds the samples of docs/forms/key-value.md.
package admin

import (
	"halogenhq.dev/halogen/form"

	"shop/models"
)

//#region forms/tags-input/key-value-1

// SpecificationsForm lists the product's specifications.
func SpecificationsForm(p *models.Product) *form.Form {
	return form.New(
		form.NewKeyValue(&p.Specifications),
	)
}

//#endregion forms/tags-input/key-value-1

//#region forms/tags-input/key-value-labels

// NamedSpecificationsForm names the columns and suggests a row.
func NamedSpecificationsForm(p *models.Product) *form.Form {
	return form.New(
		form.NewKeyValue(&p.Specifications).
			KeyLabel("Specification").
			ValueLabel("Detail").
			KeyPlaceholder("Weight").
			ValuePlaceholder("250 g"),
	)
}

//#endregion forms/tags-input/key-value-labels

//#region forms/tags-input/key-value-3

// FixedSpecificationsForm changes the values alone.
func FixedSpecificationsForm(p *models.Product) *form.Form {
	return form.New(
		form.NewKeyValue(&p.Specifications).
			WithoutAdding().
			WithoutDeleting().
			WithoutEditingKeys(),
	)
}

//#endregion forms/tags-input/key-value-3

//#region forms/tags-input/key-value-fixed-values

// LockedValuesForm changes the keys alone.
func LockedValuesForm(p *models.Product) *form.Form {
	return form.New(
		form.NewKeyValue(&p.Specifications).WithoutEditingValues(),
	)
}

//#endregion forms/tags-input/key-value-fixed-values

//#region forms/tags-input/key-value-support-hours

// SupportHoursForm keeps the days in the team's order.
func SupportHoursForm(s *models.Setting) *form.Form {
	return form.New(
		form.NewKeyValue(&s.SupportHours).
			KeyLabel("Days").
			ValueLabel("Hours").
			ReorderableWithButtons(),
	)
}

//#endregion forms/tags-input/key-value-support-hours
