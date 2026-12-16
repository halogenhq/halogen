// Package admin holds the suppliers that stores share through a join table,
// of the Go edition's page "Assign tenant ownership to records"
// (docs/go/tenancy/ownership.md).
package admin

import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/docs/tenancy/ownership/models"
)

//#region tenancy/ownership/4

func everyone(context.Context, *models.User) error { return nil }

func admins(_ context.Context, user *models.User) error {
	return auth.Allow(user.Role == models.RoleAdmin)
}

// Suppliers are the suppliers linked to the selected store.
func Suppliers() *halogen.Resource[models.Supplier, models.User] {
	return panels.NewResource[models.Supplier]().
		Policy(halogen.Policy[models.Supplier, models.User]{
			ViewAny: func() auth.Ability[models.User] { return everyone },
			Create:  func() auth.Ability[models.User] { return admins },
			Update:  func(*models.Supplier) auth.Ability[models.User] { return admins },
			Delete:  func(*models.Supplier) auth.Ability[models.User] { return admins },
		}).
		TenantOwnershipRelationship(func(s *models.Supplier) *[]models.Store { return &s.Stores }).
		RecordTitleAttribute(func(s *models.Supplier) *string { return &s.Name }).
		Form(func(s *models.Supplier) *form.Form {
			return form.New(
				form.NewTextInput(&s.Name).Required().MaxLength(255),
				form.NewTextInput(&s.Email).Email().Required(),
			)
		}).
		Table(func(s *models.Supplier) *table.Table {
			return table.New(
				table.NewTextColumn(&s.Name).Searchable(),
				table.NewTextColumn(&s.Email),
			)
		})
}

//#endregion tenancy/ownership/4

var panels = halogen.For[models.User]()
