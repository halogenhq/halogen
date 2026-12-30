package samples

import (
	"strconv"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/factory"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/admin"
	"shop/bootstrap"
	"shop/database/factories"
	textentry "shop/docs/infolists/text-entry/admin"
	"shop/models"
	"shop/policies"
)

func TestTheOrderNumberEntryCannotShowADate(t *testing.T) {
	options := bootstrap.Options()
	orders := admin.Orders().NavigationGroup("").Infolist(textentry.InvalidDate)
	panel := halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).Resources(orders)
	options.Packages = []laravel.Package{panel}
	_, err := laravel.New(options)
	const want = "halogen: the admin panel's orders resource: its infolist: the number entry, whose type is string, shows a date, which only a time.Time or a date.Date column holds"
	if err == nil || !strings.HasSuffix(err.Error(), want) {
		t.Fatalf("expected %q, got %v", want, err)
	}
}

func TestTheModalsOfRelatedRecordsShowTheMarkdownOfTheirEntries(t *testing.T) {
	products := panels.NewResource[models.Product]().Policy(allowed[models.Product]()).WithoutCreatePage().
		Form(func(p *models.Product) *form.Form {
			return form.New(form.NewSelect(&p.CategoryID).Relationship(&p.Category, &p.Category.Name).EditOptionForm())
		}).
		Table(func(p *models.Product) *table.Table { return table.New(table.NewTextColumn(&p.Name)) })
	categories := admin.Categories().Form(func(c *models.Category) *form.Form {
		return form.New(
			form.NewTextInput(&c.Name).Required().HiddenOn(schema.OperationEdit),
			form.NewTextInput(&c.Slug).Required(),
			entries.NewTextEntry(&c.Name).Markdown(),
		)
	})
	orders := panels.NewRelationManager(func(c *models.Customer) *[]models.Order { return &c.Orders }).
		Form(func(o *models.Order) *form.Form {
			return form.New(form.NewTextarea(&o.Notes).HiddenOn(schema.OperationEdit), entries.NewTextEntry(&o.Notes).Markdown())
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number))
		}).
		RecordActions(action.NewViewAction(), action.NewEditAction())
	sold := panels.NewResource[models.Order]().Policy(allowed[models.Order]()).WithoutCreatePage().
		Form(func(o *models.Order) *form.Form { return form.New(form.NewTextInput(&o.Number).Required()) }).
		Table(func(o *models.Order) *table.Table { return table.New(table.NewTextColumn(&o.Number)) })
	client := serve(t, products, categories, customers(orders), sold)
	owner := client.Create(factories.User)
	category := client.Create(factories.Category.State(func(_ *factory.Faker, c *models.Category) { c.Name = "Studio *sound*" }))
	order := client.Create(factories.Order.State(func(_ *factory.Faker, o *models.Order) { o.Notes = new("Ring *twice*") }))
	browser := client.ActingAs(&owner)

	browser.GetJSON("/admin/products/fields/category_id/option-form/"+strconv.FormatInt(category.ID, 10)).AssertOK().
		AssertJSONPath("record.name", "Studio <em>sound</em>")
	related := "/admin/customers/" + strconv.FormatInt(order.CustomerID, 10) + "/relations/orders/" + order.Number
	browser.GetJSON(related).AssertOK().AssertJSONPath("record.notes", "Ring <em>twice</em>")
	browser.GetJSON(related+"?operation=view").AssertOK().AssertJSONPath("record.notes", "Ring <em>twice</em>")
}
