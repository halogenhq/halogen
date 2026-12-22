// Package admin holds the samples of the page "Conditional Fields"
// (docs/forms/conditional-fields.md) that change a value on its way.
package admin

import (
	"strings"

	"halogenhq.dev/halogen/form"

	"shop/models"
)

//#region forms/expressions/transforming-values-4

// EmailForm lowercases an address before the unique rule checks it.
func EmailForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewTextInput(&c.Email).
			Email().
			Required().
			Unique().
			DehydrateStateFunc(func(email any) any {
				if text, ok := email.(string); ok {
					return strings.ToLower(text)
				}

				return email
			}),
	)
}

//#endregion forms/expressions/transforming-values-4

//#region forms/expressions/transforming-values-5

// NameForm writes a name with single spaces between its words.
func NameForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewTextInput(&c.Name).
			Required().
			MaxLength(255).
			MutateDehydratedStateFunc(func(name string) string {
				return strings.Join(strings.Fields(name), " ")
			}),
	)
}

//#endregion forms/expressions/transforming-values-5
