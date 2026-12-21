package admin

import (
	"strings"

	"halogenhq.dev/halogen/form"

	"shop/models"
)

//#region forms/expressions/transforming-values-3

// Phone keeps the digits of a phone number typed with punctuation.
func Phone(c *models.Customer) *form.TextInput {
	return form.NewTextInput(&c.Phone).
		Tel().
		StripCharacters("(", ")", "-", " ").
		MaxLength(32)
}

//#endregion forms/expressions/transforming-values-3

//#region forms/expressions/transforming-values-4

// Email lowercases an address before its unique check sees it.
func Email(c *models.Customer) *form.TextInput {
	return form.NewTextInput(&c.Email).
		Email().
		Required().
		Unique().
		DehydrateStateFunc(func(email any) any {
			if text, ok := email.(string); ok {
				return strings.ToLower(text)
			}
			return email
		})
}

//#endregion forms/expressions/transforming-values-4

//#region forms/expressions/transforming-values-5

// Name writes a customer's name with single spaces between its words.
func Name(c *models.Customer) *form.TextInput {
	return form.NewTextInput(&c.Name).
		Required().
		MaxLength(255).
		MutateDehydratedStateFunc(func(name string) string {
			return strings.Join(strings.Fields(name), " ")
		})
}

//#endregion forms/expressions/transforming-values-5
