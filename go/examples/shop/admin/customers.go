package admin

import (
	"go.laravel.com/model"
	"go.laravel.com/validation/rule"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Customers is the people who buy from the shop: a list that searches them
// by name and sorts them by name, country, how many orders each has placed
// and the day they joined, and the form that writes how to reach them, the
// discount a loyal customer takes and the newsletters they asked for, which
// the whole team saves, and an import of a sheet of customers. A customer's
// View page reads how to reach them, their orders as the rows of a table and
// the addresses they ship to as cards.
func Customers() *halogen.Resource[models.Customer, models.User] {
	return halogen.NewResource[models.Customer, models.User]().
		Policy(halogen.Policy[models.Customer, models.User]{
			ViewAny: policies.ViewAnyCustomers,
			Create:  policies.CreateCustomer,
			Update:  policies.UpdateCustomer,
			Delete:  policies.DeleteCustomer,
		}).
		NavigationIcon(schema.IconUsers).
		NavigationGroup(sales).
		NavigationSort(2).
		RecordTitleAttribute(func(c *models.Customer) *string { return &c.Name }).
		Import(customersImport).
		Form(func(c *models.Customer) *form.Form {
			return form.New(
				form.NewTextInput(&c.Name).Required().MaxLength(255),
				form.NewTextInput(&c.Email).Email().Required().Unique(),
				form.NewTextInput(&c.Phone).Tel().MaxLength(32),
				form.NewTextInput(&c.Country).Required().MaxLength(100),
				form.NewSlider(&c.Discount).
					MaxValue(30).
					Step(5).
					HelperText("Percent off every order the customer places."),
				form.NewCheckboxList(&c.Newsletters).
					EnumOptions(models.Newsletters...).
					Descriptions(models.NewsletterDescriptions()).
					Columns(2).
					BulkToggleable(),
				form.NewTagsInput(&c.Tags).
					Suggestions("wholesale", "vip", "press").
					TagRules(rule.AlphaDash, rule.Max(20)).
					MaxItems(5),
			)
		}).
		Infolist(func(c *models.Customer) *entries.Infolist {
			return entries.New(
				entries.NewTextEntry(&c.Name).
					HiddenLabel().
					Size(schema.TextSizeLG).
					Weight(schema.FontWeightSemibold).
					ColumnSpanFull(),
				entries.NewTextEntry(&c.Email).
					Icon(schema.IconMail).
					URLFunc(func(c *models.Customer) string { return "mailto:" + c.Email }).
					Copyable(),
				entries.NewTextEntry(&c.Phone).Icon(schema.IconPhone).Placeholder("No phone"),
				entries.NewTextEntry(&c.Country),
				entries.NewTextEntry(&c.CreatedAt).Label("Customer since").Date(),
				entries.NewRelationshipRepeatableEntry(&c.Orders).
					Label("Orders").
					Placeholder("No orders yet").
					Schema(func(o *models.Order) []form.Component {
						return []form.Component{
							entries.NewTextEntry(&o.Number).Prefix("#"),
							entries.NewTextEntry(&o.Status).
								Badge().
								Labels(statusLabels(models.OrderStatuses)...).
								Colors(statusColors(models.OrderStatuses)...),
							entries.NewTextEntry(&o.Total).Money("USD"),
							entries.NewTextEntry(&o.PlacedAt).Date(),
						}
					}).
					Table(
						entries.NewTableColumn("Order"),
						entries.NewTableColumn("Status"),
						entries.NewTableColumn("Total").Alignment(schema.AlignmentEnd).Width("8rem"),
						entries.NewTableColumn("Placed"),
					).
					ColumnSpanFull(),
				entries.NewRepeatableEntry(&c.Addresses).
					Label("Addresses").
					Placeholder("No addresses").
					Grid(2).
					Columns(2).
					Schema(func(a *models.Address) []form.Component {
						return []form.Component{
							entries.NewTextEntry(&a.Label).HiddenLabel().Weight(schema.FontWeightMedium),
							entries.NewIconEntry(&a.Primary).
								Boolean().
								Labels(table.ValueLabel(true, "Primary"), table.ValueLabel(false, "Other")).
								IconOnly(),
							entries.NewTextEntry(&a.Street).ColumnSpanFull(),
							entries.NewTextEntry(&a.City),
							entries.NewTextEntry(&a.Country),
						}
					}).
					WithoutMaxItemsForProcessing().
					ColumnSpanFull(),
			)
		}).
		Table(func(c *models.Customer) *table.Table {
			return table.New(
				table.NewTextColumn(&c.Name).Description(&c.Email).Sortable().Searchable(),
				table.NewTextColumn(&c.Country).Sortable(),
				table.NewCountTextColumn(&c.Orders).Label("Orders").Sortable(),
				table.NewTextColumn(&c.CreatedAt).Label("Customer since").Date().Sortable(),
			).Filters(
				table.NewQueryTernaryFilter("has_orders").
					Label("Has ordered").
					TrueLabel("Has ordered").
					FalseLabel("Never ordered").
					QueryFunc(hasOrders),
			)
		})
}

// hasOrders keeps the customers who placed an order, or for no, those who
// never did.
func hasOrders(query *model.Builder[models.Customer], _ *models.User, value bool) *model.Builder[models.Customer] {
	if value {
		return query.Has("orders")
	}

	return query.DoesntHave("orders")
}
