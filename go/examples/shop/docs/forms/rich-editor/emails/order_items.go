package emails

//#region forms/rich-editor/html-merge-tag
import (
	"context"
	"html/template"

	"halogenhq.dev/halogen/richcontent"

	"shop/models"
)

// MessageWithItems returns the email's message, with the order's items as a
// template renders them.
func MessageWithItems(ctx context.Context, text string, order *models.Order, items template.HTML) (string, error) {
	return richcontent.NewRenderer().
		MergeTagsFunc(func(name string) (string, bool) { return order.Number, name == "order_number" }).
		MergeTagsHTMLFunc(func(name string) (string, bool) { return string(items), name == "items" }).
		HTML(ctx, text)
}

//#endregion forms/rich-editor/html-merge-tag
