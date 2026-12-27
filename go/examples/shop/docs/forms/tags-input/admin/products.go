package admin

import (
	"context"
	"time"

	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/str"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

//#region forms/tags-input/related

// TagNames keeps a product's tags by name in its product_tag rows.
type TagNames struct{}

// Load returns the names of the tags of each of products.
func (TagNames) Load(ctx context.Context, products []*models.Product) ([][]string, error) {
	names := make([][]string, len(products))
	for i, product := range products {
		tags, err := db.Table("product_tag").WhereEq("product_id", product.ID).Pluck[int64](ctx, "tag_id")
		if err != nil {
			return nil, err
		}
		if names[i], err = db.Table("tags").WhereIn("id", tags).Pluck[string](ctx, "name"); err != nil {
			return nil, err
		}
	}

	return names, nil
}

// Search returns the first 20 tags whose name contains search.
func (TagNames) Search(ctx context.Context, search string) ([]schema.SelectOption, error) {
	names, err := db.Table("tags").WhereContains("name", search).OrderBy("name").Limit(20).Pluck[string](ctx, "name")

	return nameOptions(names), err
}

// Labels returns the options of the tags among names that exist.
func (TagNames) Labels(ctx context.Context, names []string) ([]schema.SelectOption, error) {
	names, err := db.Table("tags").WhereIn("name", names).Pluck[string](ctx, "name")

	return nameOptions(names), err
}

func nameOptions(names []string) []schema.SelectOption {
	options := make([]schema.SelectOption, len(names))
	for i, name := range names {
		options[i] = schema.SelectOption{Value: name, Label: name}
	}

	return options
}

// Save links product to the tags of names, and creates those that don't exist.
func (TagNames) Save(ctx context.Context, product *models.Product, names []string, _ *form.Save) (*form.Change, error) {
	tags := make([]int64, len(names))
	for i, name := range names {
		tag, err := model.Query[models.Tag]().WhereEq("name", name).OrWhere("slug", "=", str.Slug(name)).First(ctx)
		if db.IsNotFound(err) {
			tag = models.Tag{Name: name, Slug: str.Slug(name)}
			err = model.Create(ctx, &tag)
		}
		if err != nil {
			return nil, err
		}
		tags[i] = tag.ID
	}
	_, err := model.Sync(ctx, product, "tags", tags)

	return nil, err
}

// TagNamesForm suggests the tags that the store has.
func TagNamesForm(p *models.Product) *form.Form {
	return form.New(
		form.NewRelatedTagsInput[models.Product](&p.TagNames, TagNames{}),
	)
}

//#endregion forms/tags-input/related

//#region forms/tags-input/search-debounce

// PatientTagsForm waits half a second before it searches.
func PatientTagsForm(p *models.Product) *form.Form {
	return form.New(
		form.NewRelatedTagsInput[models.Product](&p.TagNames, TagNames{}).SearchDebounce(500 * time.Millisecond),
	)
}

//#endregion forms/tags-input/search-debounce
