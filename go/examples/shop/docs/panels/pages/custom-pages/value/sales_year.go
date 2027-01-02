// Package admin holds the page of a year's sales for docs/panels/custom-pages.md.
package admin

import (
	"context"
	"net/http"

	"go.laravel.com/date"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"

	shop "shop/admin"
	"shop/models"
	"shop/policies"
)

var panels = halogen.For[models.User]()

// The year that the shop opened in.
const opened = 2021

//#region panels/custom-pages/value

// SalesYearProps is what the SalesYear component receives as props.
type SalesYearProps struct {
	Year   int `json:"year"`
	Orders int `json:"orders"`
}

// SalesYear shows the orders of the year in its address, as /admin/sales/2026.
type SalesYear struct{}

func (SalesYear) Component() string { return "SalesYear" }

func (SalesYear) Slug() string { return "sales/{year}" }

func (SalesYear) Title(context.Context) string { return "Sales of the year" }

func (SalesYear) Authorize(ctx context.Context, user *models.User) error {
	return policies.ViewAnyOrders()(ctx, user)
}

func (SalesYear) Props(ctx context.Context, _ *models.User, _ struct{}) (SalesYearProps, error) {
	year, err := halogen.PathValue[int](ctx, "year")
	if err != nil {
		return SalesYearProps{}, err
	}
	if year < opened || year > date.Now(ctx).Year() {
		return SalesYearProps{}, web.Errorf(http.StatusNotFound, "The shop sold nothing in %d.", year)
	}
	scoped, err := shop.Orders().ScopedQuery(ctx)
	if err != nil {
		return SalesYearProps{}, err
	}
	orders, err := scoped.WhereYear("placed_at", "=", year).Count(ctx)

	return SalesYearProps{Year: year, Orders: orders}, err
}

//#endregion panels/custom-pages/value

// SalesYearPage registers the page.
func SalesYearPage() *halogen.CustomPage[models.User] {
	return halogen.NewCustomPage(SalesYear{})
}

// Dashboard links to the sales of the current year.
func Dashboard() *halogen.Dashboard[models.User, struct{}] {
	return panels.NewDashboard[struct{}]("").
		//#region panels/custom-pages/value-link
		HeaderActions(
			action.NewPageURLAction("This year's sales").
				URLFunc(func(ctx context.Context, _ *models.User) (string, error) {
					return halogen.PageURL(ctx, SalesYear{}, "year", date.Now(ctx).Year())
				}),
		)
	//#endregion panels/custom-pages/value-link
}
