package admin

//#region resources/index/create-a-resource-3
import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

// Customers is the customer resource: the list that searches and sorts
// them, and the form that writes them.
func Customers() *Resource[models.Customer] {
	everyone := func(context.Context, *models.User) error { return nil }
	each := func(*models.Customer) auth.Ability[models.User] { return everyone }

	return panels.NewResource[models.Customer]().
		RecordTitleAttribute(func(p *models.Customer) *string { return &p.Name }).
		// Every user whom the panel lets in may view, create, edit and delete
		// every customer: narrow each ability to the application's rules
		// before deploying.
		Policy(Policy[models.Customer]{
			ViewAny: func() auth.Ability[models.User] { return everyone },
			Create:  func() auth.Ability[models.User] { return everyone },
			Update:  each,
			Delete:  each,
		}).
		Form(func(p *models.Customer) *form.Form {
			return form.New(
				form.NewTextInput(&p.Name).MaxLength(255).Required(),
				form.NewTextInput(&p.Email).Email().MaxLength(255).Required().Unique(),
				form.NewTextInput(&p.Phone).MaxLength(32),
				form.NewTextInput(&p.Country).MaxLength(100).Required(),
				form.NewTextInput(&p.Region).MaxLength(100),
				form.NewDatePicker(&p.Birthday),
				form.NewCheckboxList(&p.Newsletters).EnumOptions(models.NewsletterNewArrivals, models.NewsletterOffers, models.NewsletterBackInStock),
				form.NewTextInput(&p.Discount),
				form.NewTagsInput(&p.Tags),
				form.NewCheckboxList(&p.ContactChannels).EnumOptions(models.ContactChannelEmail, models.ContactChannelSMS, models.ContactChannelPhone),
			)
		}).
		Table(func(p *models.Customer) *table.Table {
			return table.New(
				table.NewTextColumn(&p.ID).Label("ID").Sortable(),
				table.NewTextColumn(&p.Name).Searchable().Sortable(),
				table.NewTextColumn(&p.Email).Searchable().Sortable(),
				table.NewTextColumn(&p.Phone).Searchable().Sortable(),
				table.NewTextColumn(&p.Country).Searchable().Sortable(),
				table.NewTextColumn(&p.Region).Searchable().Sortable(),
				table.NewTextColumn(&p.CreatedAt).DateTime().Sortable().ToggleableHiddenByDefault(),
				table.NewTextColumn(&p.UpdatedAt).DateTime().Sortable().ToggleableHiddenByDefault(),
				table.NewTextColumn(&p.DeletedAt).DateTime().Sortable().ToggleableHiddenByDefault(),
				table.NewTextColumn(&p.Birthday).Date().Sortable(),
				table.NewTextColumn(&p.Discount).Numeric(0).Sortable(),
				table.NewTextColumn(&p.Tags).Badge(),
			)
		}).
		RelationManagers(CustomerOrders())
}

//#endregion resources/index/create-a-resource-3
