package admin

import (
	"context"

	"go.laravel.com/model"
	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"

	"halogenhq.dev/halogen/api"
	"halogenhq.dev/halogen/tenancy"

	"demo/admin/newsroom"
	"demo/models"
	"demo/policies"
)

// DeliveryStats is what a script reads of an issue's delivery.
type DeliveryStats struct {
	IssueID   int64 `json:"issue_id"`
	Delivered int32 `json:"delivered"`
	Opened    int32 `json:"opened"`
	Bounced   int32 `json:"bounced"`
}

// ReportedDelivery is what the newsletter's provider reports of an issue,
// which fills its delivery.
type ReportedDelivery struct {
	IssueID   int64 `json:"issue_id"`
	Delivered int32 `json:"delivered"`
	Opened    int32 `json:"opened"`
	Bounced   int32 `json:"bounced"`
}

// Rules are the report's own: counts of no fewer than nothing, and no more
// readers who opened the issue than addresses that took it.
func (r *ReportedDelivery) Rules() validation.Rules {
	return validation.For(r,
		rule.Field(&r.IssueID, rule.Required),
		rule.Field(&r.Delivered, rule.Required, rule.Min(0)),
		rule.Field(&r.Opened, rule.Required, rule.Min(0), rule.LTE(&r.Delivered)),
		rule.Field(&r.Bounced, rule.Required, rule.Min(0)),
	)
}

// Deliveries is the newsletter's deliveries, which its provider's script
// reports on an editor's token, and the weekly digest and the assistant read.
// No desk works on them, so the resource has no pages.
func Deliveries() *Resource[models.Delivery] {
	return panels.NewResource[models.Delivery]().
		ModelLabel(newsroom.Words.Label("deliveries.model")).
		PluralModelLabel(newsroom.Words.Label("deliveries.plural")).
		// It names the deliveries where a staff member gives a token access to them.
		NavigationLabel(newsroom.Words.Label("deliveries.navigation")).
		// Its one writer reports every count afresh, so the last report stands whatever the script read before.
		WithoutVersionCheck().
		TenantOwnershipRelationship(func(d *models.Delivery) **models.Issue { return &d.Issue }).
		Policy(Policy[models.Delivery]{
			Owner:   "DeliveryPolicy",
			ViewAny: policies.ViewAnyDeliveries,
			View:    policies.ViewDelivery,
			Create:  policies.CreateDelivery,
			Update:  policies.UpdateDelivery,
			Delete:  policies.DeleteDelivery,
		}).
		Representation(func(delivery *models.Delivery) DeliveryStats {
			return DeliveryStats{IssueID: delivery.IssueID, Delivered: delivery.Delivered, Opened: delivery.Opened, Bounced: delivery.Bounced}
		}).
		Input(func(report ReportedDelivery, delivery *models.Delivery) {
			delivery.IssueID, delivery.Delivered, delivery.Opened, delivery.Bounced = report.IssueID, report.Delivered, report.Opened, report.Bounced
		}).
		// An issue of the request's title, which has one delivery.
		RulesFunc(func(d *models.Delivery) *int64 { return &d.IssueID }, func(ctx context.Context, delivery *models.Delivery) ([]validation.Rule, error) {
			// No title's key is 0, so a write that no title's request makes reports on no issue.
			title, _ := tenancy.Key[int64](ctx)
			once := model.Unique[models.Delivery]("issue_id")
			if delivery != nil {
				once = once.Ignore(delivery)
			}
			return []validation.Rule{model.Exists[models.Issue]("id").Where("publication_id", title), once}, nil
		}).
		API(func(*models.Delivery) *api.Access {
			return api.NewReadAccess().Create().Update().Description("How each issue of the newsletter reached its readers, as its provider reports it.")
		})
}
