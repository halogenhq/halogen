// Package findings holds the declarations that halogen:doctor reports on, of
// the Go edition's page "Check a release with halogen:doctor"
// (docs/go/deployment/doctor.md).
package findings

import (
	"context"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

var panels = halogen.For[models.User]()

type (
	Resource[M any] = halogen.Resource[M, models.User]
	Policy[M any]   = halogen.Policy[M, models.User]
)

// Listing reads the products' table with a field that the table lacks and
// two whose nullability isn't the column's.
type Listing struct {
	model.Model

	ID          int64     `json:"id"`
	Name        *string   `json:"name"`
	Description string    `json:"description"`
	Weight      int       `json:"weight"`
	CreatedAt   time.Time `json:"created_at"`
	UpdatedAt   time.Time `json:"updated_at"`
}

// TableName names the products' table.
func (Listing) TableName() string { return "products" }

// Coupon reads a table that no migration created.
type Coupon struct {
	model.Model

	ID   int64  `json:"id"`
	Code string `json:"code"`
}

func everyone(context.Context, *models.User) error { return nil }

func policy[M any]() Policy[M] {
	return Policy[M]{
		ViewAny: func() auth.Ability[models.User] { return everyone },
		Create:  func() auth.Ability[models.User] { return everyone },
		Update:  func(*M) auth.Ability[models.User] { return everyone },
		Delete:  func(*M) auth.Ability[models.User] { return everyone },
	}
}

// Listings lists the products as Listing reads them.
func Listings() *Resource[Listing] {
	return panels.NewResource[Listing]().Slug("listings").Policy(policy[Listing]()).
		Form(func(l *Listing) *form.Form {
			return form.New(form.NewTextInput(&l.Name), form.NewTextInput(&l.Description).Required(), form.NewTextInput(&l.Weight).Integer().Required())
		}).
		Table(func(l *Listing) *table.Table { return table.New(table.NewTextColumn(&l.Name)) })
}

// Coupons lists a table that doesn't exist.
func Coupons() *Resource[Coupon] {
	return panels.NewResource[Coupon]().Policy(policy[Coupon]()).
		Form(func(c *Coupon) *form.Form { return form.New(form.NewTextInput(&c.Code).Required()) }).
		Table(func(c *Coupon) *table.Table { return table.New(table.NewTextColumn(&c.Code)) })
}

// ProductNames checks that a product's name is unique, which no unique
// index backs.
func ProductNames() *Resource[models.Product] {
	return panels.NewResource[models.Product]().Slug("product-names").Policy(policy[models.Product]()).
		Form(func(p *models.Product) *form.Form { return form.New(form.NewTextInput(&p.Name).Required().Unique()) }).
		Table(func(p *models.Product) *table.Table { return table.New(table.NewTextColumn(&p.Name)) })
}
