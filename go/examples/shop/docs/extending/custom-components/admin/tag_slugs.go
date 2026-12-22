package admin

import (
	"context"
	"fmt"
	"slices"
	"strings"

	"go.laravel.com/db"
	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// TagSlugs keeps a product's tags by slug in its product_tag rows, up to
// Limit of them.
type TagSlugs struct {
	Limit int
}

// Load returns the slugs of the tags of each of products.
func (TagSlugs) Load(ctx context.Context, products []*models.Product) ([][]string, error) {
	slugs := make([][]string, len(products))
	for i, product := range products {
		tags, err := tagsOf(ctx, product)
		if err != nil {
			return nil, err
		}
		if slugs[i], err = db.Table("tags").WhereIn("id", tags).Pluck[string](ctx, "slug"); err != nil {
			return nil, err
		}
	}

	return slugs, nil
}

//#region extending/custom-components/related-check

// Check refuses more tags than the limit, and a slug that no tag has.
func (t TagSlugs) Check(ctx context.Context, _ *models.Product, slugs []string, check *form.Check) error {
	var invalid validation.Errors
	if len(slugs) > t.Limit {
		invalid.Add(check.Field, fmt.Sprintf("Choose up to %d tags.", t.Limit))
	}
	known, err := db.Table("tags").WhereIn("slug", slugs).Pluck[string](ctx, "slug")
	if err != nil {
		return err
	}
	for place, slug := range slugs {
		if !slices.Contains(known, slug) {
			invalid.Add(fmt.Sprintf("%s.%d", check.Field, place), "This tag doesn't exist.")
		}
	}
	if len(invalid) > 0 {
		return &web.InputError{Fields: invalid}
	}

	return nil
}

//#endregion extending/custom-components/related-check

//#region extending/custom-components/related-version

// Version compares the slugs whatever their order.
func (TagSlugs) Version(slugs []string) any {
	return slices.Sorted(slices.Values(slugs))
}

//#endregion extending/custom-components/related-version

//#region extending/custom-components/related-problems

// Problems refuses a limit that leaves no room for a tag.
func (t TagSlugs) Problems() []string {
	if t.Limit == 0 {
		return []string{"the tag limit is 0, so nobody could add a tag"}
	}

	return nil
}

//#endregion extending/custom-components/related-problems

//#region extending/custom-components/related-search

type tagOption struct {
	Name string `db:"name"`
	Slug string `db:"slug"`
}

// Search returns the first 20 tags whose name contains search.
func (TagSlugs) Search(ctx context.Context, search string) ([]schema.SelectOption, error) {
	tags, err := db.Table("tags").WhereContains("name", search).OrderBy("name").Limit(20).Get[tagOption](ctx)

	return tagOptions(tags), err
}

// Labels returns the options of slugs.
func (TagSlugs) Labels(ctx context.Context, slugs []string) ([]schema.SelectOption, error) {
	tags, err := db.Table("tags").WhereIn("slug", slugs).Get[tagOption](ctx)

	return tagOptions(tags), err
}

func tagOptions(tags []tagOption) []schema.SelectOption {
	options := make([]schema.SelectOption, len(tags))
	for i, tag := range tags {
		options[i] = schema.SelectOption{Value: tag.Slug, Label: tag.Name}
	}

	return options
}

//#endregion extending/custom-components/related-search

//#region extending/custom-components/related-save

// Save links product to the tags of slugs in place of those that it had.
func (TagSlugs) Save(ctx context.Context, product *models.Product, slugs []string, save *form.Save) (*form.Change, error) {
	before, err := tagsOf(ctx, product)
	if err != nil {
		return nil, err
	}
	after, err := db.Table("tags").WhereIn("slug", slugs).Pluck[int64](ctx, "id")
	if err != nil {
		return nil, err
	}
	if err := tagProduct(ctx, product, after); err != nil {
		return nil, err
	}

	old, err := tagNames(ctx, before)
	if err != nil {
		return nil, err
	}
	names, err := tagNames(ctx, after)
	if err != nil || save.Created || slices.Equal(old, names) {
		return nil, err
	}

	return &form.Change{Old: old, New: names}, nil
}

//#endregion extending/custom-components/related-save

func tagNames(ctx context.Context, tags []int64) ([]string, error) {
	return db.Table("tags").WhereIn("id", tags).OrderBy("name").Pluck[string](ctx, "name")
}

//#region extending/custom-components/related-replicate

// Replicate links replica to the tags of source.
func (TagSlugs) Replicate(ctx context.Context, source, replica *models.Product, _ *form.Save) error {
	tags, err := tagsOf(ctx, source)
	if err != nil {
		return err
	}

	return tagProduct(ctx, replica, tags)
}

//#endregion extending/custom-components/related-replicate

//#region extending/custom-components/related-import

// Import reads the slugs between the cell's commas.
func (TagSlugs) Import(_ context.Context, cell string) ([]string, error) {
	slugs := []string{}
	for slug := range strings.SplitSeq(cell, ",") {
		if slug = strings.TrimSpace(slug); slug != "" {
			slugs = append(slugs, slug)
		}
	}

	return slugs, nil
}

//#endregion extending/custom-components/related-import

// tagsOf returns the keys of product's tags.
func tagsOf(ctx context.Context, product *models.Product) ([]int64, error) {
	return db.Table("product_tag").WhereEq("product_id", product.ID).Pluck[int64](ctx, "tag_id")
}

// tagProduct links product to tags alone.
func tagProduct(ctx context.Context, product *models.Product, tags []int64) error {
	if _, err := db.Table("product_tag").WhereEq("product_id", product.ID).Delete(ctx); err != nil {
		return err
	}
	if len(tags) == 0 {
		return nil
	}
	rows := make([]db.Values, len(tags))
	for i, tag := range tags {
		rows[i] = db.Values{"product_id": product.ID, "tag_id": tag}
	}

	return db.Table("product_tag").Insert(ctx, rows...)
}

// TagsForm picks up to five tags for a product.
func TagsForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.Name).Required(),
		form.NewRelatedCustomField[models.Product](&p.TagSlugs, "TagPicker", TagSlugs{Limit: 5}),
	)
}
