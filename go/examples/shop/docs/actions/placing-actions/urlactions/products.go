package admin

//#region actions/placing-actions/url-actions-5
import (
	"context"
	"strconv"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/widgets"

	"shop/models"
	"shop/policies"
)

// Drafts opens products, the panel's products resource, filtered to the
// drafts, with how many there are.
func Drafts(products *halogen.Resource[models.Product, models.User]) *action.ResourceURLAction {
	return action.NewResourceURLAction("Drafts").
		Icon(schema.IconPencil).
		Badge().
		Color(schema.ColorGray).
		URLFunc(func(ctx context.Context, _ *models.User) (string, error) {
			return widgets.NewListURL(products).
				Filter(func(p *models.Product) *models.ProductStatus { return &p.Status }, "draft").
				URL(ctx)
		}).
		VisibleFor(policies.CreateProduct).
		CountBadgeFunc(func(ctx context.Context, _ *models.User) (*schema.NavigationBadge, error) {
			query, err := products.ScopedQuery(ctx)
			if err != nil {
				return nil, err
			}
			drafts, err := query.Where("status", "=", models.ProductStatusDraft).Count(ctx)
			if err != nil || drafts == 0 {
				return nil, err
			}
			return &schema.NavigationBadge{Label: strconv.Itoa(drafts)}, nil
		})
}

// WithDrafts gives products the drafts' link in its list's header.
func WithDrafts(products *halogen.Resource[models.Product, models.User]) *halogen.Resource[models.Product, models.User] {
	return products.IndexHeaderActions(Drafts(products))
}

//#endregion actions/placing-actions/url-actions-5
