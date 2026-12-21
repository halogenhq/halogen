// Package admin holds the forms/layout examples for Go Shop.
package admin

//#region forms/layout/compose-1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products returns the shop's product resource.
func Products() *halogen.Resource[models.Product, models.User] {
	return panels.NewResource[models.Product]().
		Policy(halogen.Policy[models.Product, models.User]{
			ViewAny: policies.ViewAnyProducts,
			Create:  policies.CreateProduct,
			Update:  policies.UpdateProduct,
			Delete:  policies.DeleteProduct,
		}).
		RecordTitleAttribute(func(p *models.Product) *string { return &p.Name }).
		Form(func(p *models.Product) *form.Form {
			return form.New(
				form.NewFlex().From(schema.ContainerSize3XL).Schema(
					form.NewGroup().Schema(
						form.NewSection("Details").Columns(2).Schema(
							form.NewTextInput(&p.Name).Required().MaxLength(255),
							form.NewTextInput(&p.Slug).DeriveFrom(&p.Name, schema.DeriveTransformSlug).Required().Unique(),
						),
						form.NewSection("Pricing & inventory").Columns(3).Schema(
							form.NewTextInput(&p.Price).Prefix("$").Required().MinValue(0).
								Mask(schema.Mask{Money: &schema.MaskMoney{Thousands: ",", Decimal: ".", Precision: 2}}),
							form.NewTextInput(&p.SKU).Label("SKU").Required().MaxLength(32),
							form.NewTextInput(&p.Stock).MinValue(0).Default(0).Suffix("units"),
						),
						form.NewSection("Media").Schema(
							form.NewFileUpload(&p.Images).HiddenLabel().Image().Disk("public").
								Directory("products").Reorderable().MaxFiles(8),
						),
					),
					form.NewGroup().WithoutGrow().Schema(
						form.NewSection("Status").Schema(
							form.NewToggleButtons(&p.Status).EnumOptions(models.ProductStatuses...).
								Colors(map[string]schema.Color{"draft": schema.ColorGray, "active": schema.ColorSuccess, "archived": schema.ColorWarning}).
								Icons(map[string]schema.Icon{"draft": schema.IconPencil, "active": schema.IconCircleCheck, "archived": schema.IconArchive}).
								Default(models.ProductStatusDraft).Grouped().HiddenLabel(),
							form.NewToggle(&p.Featured),
						),
						form.NewSection("Organization").Schema(
							form.NewTreeSelect(&p.CategoryID, &p.Category, "name", "parent_id").Label("Category").Required(),
						),
					),
				),
			)
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(table.NewTextColumn(&p.Name).Searchable())
		})
}

//#endregion forms/layout/compose-1

//#region forms/layout/compose-2

// ThreeColumns builds the order form.
func ThreeColumns(o *models.Order) *form.Form {
	return form.New(
		form.NewTextInput(&o.Number).Prefix("#").Required().ColumnSpan(1),
		form.NewTextInput(&o.Total).Prefix("$").Required().ColumnSpan(1),
		form.NewTextInput(&o.ShippingCountry).Required().ColumnSpan(1),
		form.NewTextarea(&o.Notes).Rows(3).ColumnSpanFull(),
	).Columns(3)
}

//#endregion forms/layout/compose-2

//#region forms/layout/compose-3

// ResponsiveContact builds the customer form.
func ResponsiveContact(c *models.Customer) *form.Form {
	return form.New(
		form.NewGrid().ResponsiveColumns(schema.NewResponsive(1).
			From(schema.ContainerSizeSM, 2).From(schema.ContainerSizeXL, 4)).
			Schema(
				form.NewTextInput(&c.Name).Required(),
				form.NewTextInput(&c.Email).Email().Required(),
				form.NewTextInput(&c.Phone).Tel(),
				form.NewTextInput(&c.Country).Required(),
			),
	)
}

//#endregion forms/layout/compose-3

//#region forms/layout/compose-4

// ShippingTabs builds the order form.
func ShippingTabs(o *models.Order) *form.Form {
	return form.New(
		form.NewTabs().
			Tab(form.NewTab("Order").Icon(schema.IconShoppingCart).Schema(
				form.NewTextInput(&o.Number).Prefix("#").Required(),
				form.NewSelect(&o.CustomerID).Relationship(&o.Customer, "name").Searchable().Required(),
			)).
			Tab(form.NewTab("Shipping").Icon(schema.IconTruck).Schema(
				form.NewTextInput(&o.ShippingCountry).Required(),
				form.NewTextarea(&o.Notes).Rows(3),
			)),
	)
}

//#endregion forms/layout/compose-4

//#region forms/layout/compose-5

// Contact builds the customer form.
func Contact(c *models.Customer) *form.Form {
	return form.New(
		form.NewSection("Contact").InlineLabel().Schema(
			form.NewTextInput(&c.Email).Email().Required(),
			form.NewTextInput(&c.Phone).Tel(),
		),
	)
}

//#endregion forms/layout/compose-5

//#region forms/layout/compose-6

// NarrowForm builds the customer form.
func NarrowForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewTextInput(&c.Name).Required(),
		form.NewTextInput(&c.Email).Email().Required(),
	).MaxWidth(schema.Width4XL)
}

//#endregion forms/layout/compose-6

//#region forms/layout/compose-7

// Contents builds the product form.
func Contents(p *models.Product) *form.Form {
	return form.New(
		form.NewSection("Details").Schema(form.NewTextInput(&p.Name).Required()),
		form.NewSection("Inventory").Schema(form.NewTextInput(&p.SKU).Required()),
	).TableOfContents()
}

//#endregion forms/layout/compose-7

var panels = halogen.For[models.User]()
