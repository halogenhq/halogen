// Package emails holds the sample of the page "Text Input"
// (docs/forms/text-input.md) that fills in merge tags.
package emails

//#region forms/text-input/fill-merge-tags
import (
	"strings"

	"halogenhq.dev/halogen/richcontent"

	"shop/models"
)

// Subject returns the newsletter's subject for customer.
func Subject(text string, customer *models.Customer) string {
	firstName, _, _ := strings.Cut(customer.Name, " ")

	return richcontent.FillMergeTags(text, func(name string) (string, bool) {
		switch name {
		case "first_name":
			return firstName, true
		case "country":
			return customer.Country, true
		}
		return "", false
	})
}

//#endregion forms/text-input/fill-merge-tags
