package halogen_test

import (
	"context"
	"strconv"

	laravel "go.laravel.com"
	"go.laravel.com/auth"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"
)

type User struct {
	ID       int64  `json:"id"`
	Email    string `json:"email"`
	Password string `json:"-"`
	IsStaff  bool   `json:"is_staff"`
}

func (u User) AuthIdentifier() string  { return strconv.FormatInt(u.ID, 10) }
func (u User) AuthPassword() string    { return u.Password }
func (User) AuthRememberToken() string { return "" }

type Product struct {
	ID    int64  `json:"id"`
	Name  string `json:"name"`
	SKU   string `json:"sku"`
	Price int64  `json:"price"`
}

func ViewPanel() auth.Ability[User] {
	return func(_ context.Context, user *User) error { return auth.Allow(user.IsStaff) }
}

func ManageProduct(*Product) auth.Ability[User] {
	return func(_ context.Context, user *User) error { return auth.Allow(user.IsStaff) }
}

func Example() {
	products := halogen.NewResource[Product, User]().
		Form(func(p *Product) *form.Form {
			return form.New(
				form.NewTextInput(&p.Name).Required(),
				form.NewTextInput(&p.SKU).Required().Unique(),
				form.NewTextInput(&p.Price).Required(),
			)
		}).
		Table(func(p *Product) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Name).Description(&p.SKU).Sortable().Searchable(),
				table.NewTextColumn(&p.Price).Money("USD").DivideBy(100),
			)
		}).
		Policy(halogen.Policy[Product, User]{
			ViewAny: ViewPanel,
			Create:  ViewPanel,
			Update:  ManageProduct,
			Delete:  ManageProduct,
		})

	// The renderer's package constructs it, as react.New() does.
	var renderer interface {
		laravel.Package
		halogen.Renderer
	}

	_ = laravel.Options{
		Packages: []laravel.Package{
			renderer,
			halogen.NewPanel("admin", ViewPanel).Renderer(renderer).Resources(products),
		},
	}
}
