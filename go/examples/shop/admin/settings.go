package admin

//#region pages/schema-pages/1
import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/numeric"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// StoreSettings is what the Settings page edits of the store's settings.
type StoreSettings struct {
	StoreName             string           `json:"store_name"`
	SupportEmail          string           `json:"support_email"`
	FreeShippingThreshold *numeric.Decimal `json:"free_shipping_threshold"`
}

// SettingsPage is the store's settings, which the whole team reads and an
// admin changes.
func SettingsPage() *halogen.Page[StoreSettings, models.User] {
	return halogen.NewPage[StoreSettings, models.User]("Settings", policies.ViewPanel).
		NavigationIcon(schema.IconSettings).
		Form(func(s *StoreSettings) *form.Form {
			return form.New(
				form.NewSection("Store").Aside().Schema(
					form.NewTextInput(&s.StoreName).Required().MaxLength(100),
					form.NewTextInput(&s.SupportEmail).Email().Required(),
				),
				form.NewSection("Shipping").Aside().Schema(
					form.NewTextInput(&s.FreeShippingThreshold).
						Label("Free shipping from").
						Prefix("$").
						MinValue(0).
						HelperText("Leave it empty when shipping is never free."),
				),
			)
		}).
		MountFunc(func(ctx context.Context, _ *models.User) (*StoreSettings, error) {
			setting, err := models.CurrentSetting(ctx)
			if err != nil {
				return nil, err
			}

			return &StoreSettings{
				StoreName:             setting.StoreName,
				SupportEmail:          setting.SupportEmail,
				FreeShippingThreshold: setting.FreeShippingThreshold,
			}, nil
		}).
		SubmitFor(policies.UpdateSettings).
		SubmitFunc(func(ctx context.Context, _ *models.User, settings StoreSettings) (*halogen.Notification, error) {
			setting, err := models.CurrentSetting(ctx)
			if err != nil {
				return nil, err
			}

			return nil, model.Update(ctx, setting, db.Values{
				"store_name":              settings.StoreName,
				"support_email":           settings.SupportEmail,
				"free_shipping_threshold": settings.FreeShippingThreshold,
			})
		})
}

//#endregion pages/schema-pages/1
