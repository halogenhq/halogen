package admin

//#region forms/rich-editor/14
import (
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/richcontent"

	"shop/models"
)

// Callouts are boxed notes in a description, such as "Ships in two weeks".
var Callouts = richcontent.Plugin{
	Name:     "callouts",
	Elements: map[string][]string{"aside": {"data-tone"}},
	Nodes:    map[string][]string{"callout": {"tone"}},
}

// CalloutsForm lets the description hold callouts.
func CalloutsForm(p *models.Product) *form.Form {
	return form.New(form.NewRichEditor(&p.Description).Plugin(Callouts))
}

//#endregion forms/rich-editor/14
