package admin

import (
	"context"

	"go.laravel.com/auth"
	"go.laravel.com/db"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

//#region forms/checkbox-list/10

// TagsForm checks a product's tags among the first fifty, which a search
// box narrows.
func TagsForm(p *models.Product) *form.Form {
	return form.New(
		form.NewBelongsToManyCheckboxList(&p.Tags, "name").Columns(3).Searchable(),
	)
}

//#endregion forms/checkbox-list/10

//#region forms/checkbox-list/related

// TagSlugs keeps a product's tags by slug in its product_tag rows. Only an
// admin puts a product on sale.
type TagSlugs struct{}

type tagRow struct {
	ID   int64  `db:"id"`
	Name string `db:"name"`
	Slug string `db:"slug"`
}

// Load returns the slugs of the tags of each of products.
func (TagSlugs) Load(ctx context.Context, products []*models.Product) ([][]string, error) {
	slugs := make([][]string, len(products))
	for i, product := range products {
		tags, err := db.Table("product_tag").WhereEq("product_id", product.ID).Pluck[int64](ctx, "tag_id")
		if err != nil {
			return nil, err
		}
		if slugs[i], err = db.Table("tags").WhereIn("id", tags).Pluck[string](ctx, "slug"); err != nil {
			return nil, err
		}
	}

	return slugs, nil
}

// Options offers every tag, and keeps the sale from a staff member.
func (TagSlugs) Options(ctx context.Context, _ *models.Product) (schema.CheckboxListOptions, error) {
	tags, err := db.Table("tags").OrderBy("name").Get[tagRow](ctx)
	if err != nil {
		return schema.CheckboxListOptions{}, err
	}
	group := schema.OptionGroup{Label: "Tags"}
	for _, tag := range tags {
		group.Options = append(group.Options, schema.SelectOption{Value: tag.Slug, Label: tag.Name})
	}
	options := schema.CheckboxListOptions{OptionGroups: []schema.OptionGroup{group}}
	if user := auth.User[models.User](ctx); user == nil || user.Role != models.RoleAdmin {
		options.DisabledOptions = []string{"sale"}
	}

	return options, nil
}

// Save links product to the tags of slugs in place of those that it had.
func (TagSlugs) Save(ctx context.Context, product *models.Product, slugs []string, _ *form.Save) (*form.Change, error) {
	tags, err := db.Table("tags").WhereIn("slug", slugs).Pluck[int64](ctx, "id")
	if err != nil {
		return nil, err
	}
	if _, err := db.Table("product_tag").WhereEq("product_id", product.ID).Delete(ctx); err != nil {
		return nil, err
	}
	rows := make([]db.Values, len(tags))
	for i, tag := range tags {
		rows[i] = db.Values{"product_id": product.ID, "tag_id": tag}
	}
	if len(rows) == 0 {
		return nil, nil
	}

	return nil, db.Table("product_tag").Insert(ctx, rows...)
}

// TagSlugsForm checks a product's tags in three columns.
func TagSlugsForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.Name).Required(),
		form.NewRelatedCheckboxList[models.Product](&p.TagSlugs, TagSlugs{}).Columns(3).Searchable(),
	)
}

//#endregion forms/checkbox-list/related
