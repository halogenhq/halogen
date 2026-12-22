// Package admin holds the panel of the page "Resource pages"
// (docs/resources/listing-records.md), which adds a filter by tag to the products' list.
package admin

//#region resources/pages/tagged-filter
import (
	"context"
	"strconv"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// Panel adds a Tagged filter to the products' list.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		ResourcesFunc(func(resource halogen.PanelResource[models.User], additions *halogen.ResourceAdditions[models.User]) *halogen.ResourceAdditions[models.User] {
			if resource.Labels().Slug != "products" {
				return additions
			}
			return additions.AddFilter(halogen.NewPanelFilter("tagged", tagged).
				Label("Tagged").Placeholder("Choose tags").AlwaysVisible().
				Multiple().
				SearchResultsFunc(tagsMatching).
				OptionLabelsFunc(tagLabels))
		})
}

// tagged selects the products of the chosen tags, from the product_tag join
// table.
func tagged(_ context.Context, _ string, tags []string, _ *models.User) *db.Query {
	return db.Table("product_tag").Select("product_id").WhereIn("tag_id", tagIDs(tags))
}

// tagsMatching returns the first 50 tags whose name holds search, by name.
func tagsMatching(ctx context.Context, search string) ([]schema.SelectOption, error) {
	tags, err := model.Query[models.Tag]().WhereContains("name", search).OrderBy("name").Limit(50).Get(ctx)

	return tagOptions(tags), err
}

// tagLabels returns the chosen tags that still exist.
func tagLabels(ctx context.Context, ids []string) ([]schema.SelectOption, error) {
	tags, err := model.Query[models.Tag]().WhereIn("id", tagIDs(ids)).Get(ctx)

	return tagOptions(tags), err
}

func tagIDs(texts []string) []int64 {
	ids := make([]int64, 0, len(texts))
	for _, text := range texts {
		if id, err := strconv.ParseInt(text, 10, 64); err == nil {
			ids = append(ids, id)
		}
	}

	return ids
}

func tagOptions(tags []models.Tag) []schema.SelectOption {
	options := make([]schema.SelectOption, len(tags))
	for i, tag := range tags {
		options[i] = schema.SelectOption{Value: strconv.FormatInt(tag.ID, 10), Label: tag.Name}
	}

	return options
}

//#endregion resources/pages/tagged-filter

//#region resources/listing-records/fixed-tags

func featuredTags() *halogen.PanelFilter[models.User] {
	return halogen.NewPanelFilter("tagged", tagged).
		Options(form.Option("1", "Wireless"), form.Option("4", "Gift idea"))
}

//#endregion resources/listing-records/fixed-tags
