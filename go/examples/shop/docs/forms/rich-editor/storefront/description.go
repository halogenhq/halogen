// Package storefront holds the sample of the page "Rich Editor"
// (docs/forms/rich-editor.md) that renders a description with every option
// of its editor.
package storefront

import (
	"context"

	"halogenhq.dev/halogen/richcontent"
	"halogenhq.dev/halogen/schema"

	"shop/docs/forms/rich-editor/admin"
	"shop/models"
)

//#region forms/rich-editor/render-options

// Description returns the description's HTML, for the product's page on the
// store.
func Description(ctx context.Context, product *models.Product) (string, error) {
	if product.Description == nil {
		return "", nil
	}

	return richcontent.NewRenderer().
		CustomBlock(admin.ProductCardBlock).
		TextColors(richcontent.NewTextColor("brand", "Brand", "#3654d5").Dark("#9aaef5")).
		LinkProtocols("sms").
		Extension(admin.Callouts).
		FileAttachmentsDisk("s3").
		FileAttachmentsVisibility(schema.FileVisibilityPublic).
		HTML(ctx, *product.Description)
}

//#endregion forms/rich-editor/render-options
