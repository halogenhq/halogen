package admin

//#region forms/expressions/transforming-values-2
import "halogenhq.dev/halogen/form"

// ListingInput is a marketplace listing that an action's modal writes.
type ListingInput struct {
	Brand string `json:"brand"`
	Name  string `json:"name"`
	Title string `json:"title"`
}

// ListingTitle fills the listing's title from its brand and its name, as
// "Aria Wireless Headphones".
func ListingTitle(in *ListingInput) *form.TextInput {
	return form.NewTextInput(&in.Title).DeriveFromTemplate("{} {}", &in.Brand, &in.Name)
}

//#endregion forms/expressions/transforming-values-2
