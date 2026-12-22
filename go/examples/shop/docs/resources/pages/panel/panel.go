// Package admin holds the panel of the page "Resource pages"
// (docs/resources/listing-records.md), which adds an action to every resource's list
// and a column to the customers'.
package admin

//#region resources/pages/6
import (
	"context"
	"fmt"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/databasenotifications"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// Panel adds Flag for an admin to every row, and a count of each one's
// changes to the customers.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		DatabaseNotifications(databasenotifications.New("notifications")).
		ResourcesFunc(func(resource halogen.PanelResource[models.User], additions *halogen.ResourceAdditions[models.User]) *halogen.ResourceAdditions[models.User] {
			additions.AddRecordAction(action.NewPanelRecordAction(FlagForAdmin{}).Ability(schema.RecordAbilityView))
			// The log keys its entries by ID, as a customer's URL does.
			if resource.Labels().Slug != "customers" {
				return additions
			}

			return additions.AddColumn(halogen.NewPanelColumn("changes", changes).Label("Changes").Placeholder("0").Toggleable().ToggleableHiddenByDefault())
		})
}

// changes counts the activity log's entries of each listed customer.
func changes(ctx context.Context, slug string, keys []string, _ *models.User) (map[string]any, error) {
	logged, err := db.Table("activity_log").
		WhereEq("resource", slug).
		WhereIn("record_key", keys).
		Pluck[string](ctx, "record_key")
	if err != nil {
		return nil, err
	}
	counts := map[string]any{}
	for _, key := range logged {
		count, _ := counts[key].(int)
		counts[key] = count + 1
	}

	return counts, nil
}

// FlagForAdmin asks the shop's admins to look at a record that seems wrong,
// from any list.
type FlagForAdmin struct{}

// Definition shows the action with a flag.
func (FlagForAdmin) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.Label("Flag for an admin").Icon(schema.IconFlag)
}

// Handle tells each admin which record user flagged.
func (FlagForAdmin) Handle(ctx context.Context, user *models.User, slug, key string, _ struct{}) (*action.Result, error) {
	admins, err := model.Query[models.User]().WhereEq("role", models.RoleAdmin).Get(ctx)
	if err != nil {
		return nil, err
	}
	for _, admin := range admins {
		flagged := halogen.NewNotification(fmt.Sprintf("%s flagged %s %s", user.Name, slug, key))
		if err := flagged.SendToDatabase(ctx, &admin); err != nil {
			return nil, err
		}
	}

	return action.Success("The admins will take a look."), nil
}

//#endregion resources/pages/6

//#region resources/listing-records/placements

func review(panel *halogen.Panel[models.User]) {
	panel.ResourcesFunc(func(_ halogen.PanelResource[models.User], additions *halogen.ResourceAdditions[models.User]) *halogen.ResourceAdditions[models.User] {
		return additions.AddHeaderAction(action.NewPanelResourceAction(RequestReview{})).
			AddRecordHeaderAction(action.NewPanelRecordAction(FlagForAdmin{}).Ability(schema.RecordAbilityView)).
			AddBulkAction(action.NewPanelBulkAction(FlagSelection{}).Ability(schema.RecordAbilityView))
	})
}

type RequestReview struct{}

func (RequestReview) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.Label("Request review")
}

func (RequestReview) Handle(ctx context.Context, user *models.User, slug string, _ struct{}) (*action.Result, error) {
	admins, err := model.Query[models.User]().WhereEq("role", models.RoleAdmin).Get(ctx)
	if err != nil {
		return nil, err
	}
	for _, admin := range admins {
		message := fmt.Sprintf("%s asked you to review %s", user.Name, slug)
		if err := halogen.NewNotification(message).SendToDatabase(ctx, &admin); err != nil {
			return nil, err
		}
	}
	return action.Success("Review requested."), nil
}

type FlagSelection struct{}

func (FlagSelection) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.Atomic().SuccessNotificationTitle("Records flagged").
		FailureNotificationTitle("Could not flag the selection")
}

func (FlagSelection) Handle(ctx context.Context, user *models.User, slug, key string, _ struct{}) error {
	_, err := (FlagForAdmin{}).Handle(ctx, user, slug, key, struct{}{})
	return err
}

//#endregion resources/listing-records/placements
