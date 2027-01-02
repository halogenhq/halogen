// Package admin holds the products resource of the page "Lifecycle hooks and
// writes" (docs/resources/lifecycle-hooks.md) that keeps a category to one sale
// at a time.
package admin

//#region resources/lifecycle-hooks/overlap
import (
	"context"
	"database/sql"
	"errors"

	"go.laravel.com/model"
	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products keeps a category to one sale at a time.
func Products() *halogen.Resource[models.Product, models.User] {
	return panels.NewResource[models.Product]().
		Policy(halogen.Policy[models.Product, models.User]{
			ViewAny: policies.ViewAnyProducts,
			Create:  policies.CreateProduct,
			Update:  policies.UpdateProduct,
			Delete:  policies.DeleteProduct,
		}).
		RecordTitleAttribute(func(p *models.Product) *string { return &p.Name }).
		MutateBeforeCreate(func(ctx context.Context, data *form.FormData[models.Product]) error {
			return checkSale(ctx, data, &models.Product{})
		}).
		MutateBeforeSave(checkSale).
		Form(func(p *models.Product) *form.Form {
			return form.New(
				form.NewTextInput(&p.Name).Required().MaxLength(255),
				form.NewSelect(&p.CategoryID).Relationship(&p.Category, &p.Category.Name).Required(),
				form.NewDateTimePicker(&p.SaleStartsAt),
				form.NewDateTimePicker(&p.SaleEndsAt),
			)
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(table.NewTextColumn(&p.Name).Sortable().Searchable())
		})
}

// checkSale refuses a sale while another product of the category is on sale.
func checkSale(ctx context.Context, data *form.FormData[models.Product], product *models.Product) error {
	// A move on a calendar sends the dates alone. The product has the rest.
	category, startsAt, endsAt := product.CategoryID, product.SaleStartsAt, product.SaleEndsAt
	sale := data.Record()
	if sent, ok := data.Get(&sale.CategoryID); ok {
		category = sent
	}
	if sent, ok := data.Get(&sale.SaleStartsAt); ok {
		startsAt = sent
	}
	if sent, ok := data.Get(&sale.SaleEndsAt); ok {
		endsAt = sent
	}
	if startsAt == nil || endsAt == nil {
		return nil
	}

	// Another sale of the category waits here until this one is saved.
	if _, err := model.Query[models.Category]().LockForUpdate().Find(ctx, category); err != nil {
		return err
	}
	other, err := model.Query[models.Product]().
		WhereEq("category_id", category).
		Where("id", "!=", product.ID).
		Where("sale_starts_at", "<", *endsAt).
		Where("sale_ends_at", ">", *startsAt).
		LockForUpdate().
		First(ctx)
	if errors.Is(err, sql.ErrNoRows) {
		return nil
	}
	if err != nil {
		return err
	}

	return &web.InputError{Fields: validation.Errors{
		{Field: "sale_starts_at", Messages: []string{other.Name + " is on sale then."}},
	}}
}

//#endregion resources/lifecycle-hooks/overlap

var panels = halogen.For[models.User]()
