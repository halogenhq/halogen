// Package admin holds the settings page over a store, of the Go edition's
// page "Build a page from fields, tables and widgets"
// (docs/go/pages/schema-pages.md).
package admin

import (
	"context"
	"time"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/docs/pages/schema-pages/models"
	"shop/policies"
)

//#region pages/schema-pages/settings-store

// StoreSettings is what the Settings page edits of the store's settings.
type StoreSettings struct {
	StoreName         string       `json:"store_name"`
	SupportEmail      string       `json:"support_email"`
	PaymentGatewayKey *form.Secret `json:"payment_gateway_key"`
}

// SettingsStore is where the Settings page reads the store's settings and
// saves them.
type SettingsStore struct{}

// Mount reads the settings, with the gateway's key decrypted.
func (SettingsStore) Mount(ctx context.Context, _ *models.User) (*StoreSettings, error) {
	setting, err := models.CurrentSetting(ctx)
	if err != nil {
		return nil, err
	}
	settings := &StoreSettings{StoreName: setting.StoreName, SupportEmail: setting.SupportEmail}
	if setting.PaymentGatewayKey != nil {
		settings.PaymentGatewayKey = new(form.NewSecret(setting.PaymentGatewayKey.Value))
	}

	return settings, nil
}

// Version reads the time of the settings' last change, with their row
// locked.
func (SettingsStore) Version(ctx context.Context, _ *models.User) (string, error) {
	setting, err := model.Query[models.Setting]().LockForUpdate().First(ctx)
	if db.IsNotFound(err) {
		return "", nil
	}
	if err != nil {
		return "", err
	}

	return setting.UpdatedAt.UTC().Format(time.RFC3339Nano), nil
}

// Save writes the settings, whose key the model's column encrypts.
func (SettingsStore) Save(ctx context.Context, _ *models.User, settings StoreSettings) error {
	setting, err := models.CurrentSetting(ctx)
	if err != nil {
		return err
	}
	values := db.Values{"store_name": settings.StoreName, "support_email": settings.SupportEmail}
	if settings.PaymentGatewayKey != nil {
		values["payment_gateway_key"] = settings.PaymentGatewayKey.Expose()
	}

	return model.Update(ctx, setting, values)
}

// SettingsPage is the store's settings, which the whole team reads and an
// admin changes, through SettingsStore.
func SettingsPage() *halogen.Page[StoreSettings, models.User] {
	return halogen.NewPage[StoreSettings]("Settings", policies.ViewPanel).
		NavigationIcon(schema.IconSettings).
		Form(func(s *StoreSettings) *form.Form {
			return form.New(
				form.NewTextInput(&s.StoreName).Required().MaxLength(100),
				form.NewTextInput(&s.SupportEmail).Email().Required(),
				form.NewTextInput(&s.PaymentGatewayKey).
					Label("Payment gateway key").
					HelperText("Leave it blank to keep the current key."),
			)
		}).
		SubmitFor(policies.UpdateSettings).
		Store(SettingsStore{})
}

//#endregion pages/schema-pages/settings-store
