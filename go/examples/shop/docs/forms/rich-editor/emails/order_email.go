// Package emails holds the sample of the Go edition's page "RichEditor"
// (docs/go/forms/rich-editor.md) that renders stored content.
package emails

//#region forms/rich-editor/16
import (
	"context"
	"strings"

	"halogenhq.dev/halogen/richcontent"

	"shop/models"
)

// Message returns the email's message for customer, with their first name
// and their order's number filled in.
func Message(ctx context.Context, text string, customer *models.Customer, order *models.Order) (string, error) {
	firstName, _, _ := strings.Cut(customer.Name, " ")

	return richcontent.NewRenderer().
		MergeTagsFunc(func(name string) (string, bool) {
			switch name {
			case "first_name":
				return firstName, true
			case "order_number":
				return order.Number, true
			}
			return "", false
		}).
		HTML(ctx, text)
}

//#endregion forms/rich-editor/16
