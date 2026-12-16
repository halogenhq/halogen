package admin

//#region forms/repeater/30
import (
	"halogenhq.dev/halogen/form"

	"shop/models"
)

// ManualsForm writes the manuals of a category's products.
func ManualsForm(c *models.Category) *form.Form {
	return form.New(
		form.NewHasManyRepeater(&c.Products).
			Schema(func(p *models.Product) []form.Component {
				return []form.Component{
					form.NewTextInput(&p.Name).Required().MaxLength(255),
					form.NewFileUpload(&p.Manual).
						Disk("public").
						Directory("manuals").
						AcceptedFileTypes("application/pdf"),
				}
			}).
			Label("Manuals").
			WithoutAdding().
			WithoutDeleting(),
	)
}

//#endregion forms/repeater/30
