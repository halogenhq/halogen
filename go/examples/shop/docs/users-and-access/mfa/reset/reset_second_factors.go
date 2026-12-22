// Package admin holds the samples for docs/users/multi-factor-authentication.md.
package admin

//#region users-and-access/mfa/5
import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"shop/models"
)

// ResetSecondFactors clears every second factor that member set up.
func ResetSecondFactors(ctx context.Context, member *models.User) error {
	_, err := model.Query[models.User]().WhereEq("id", member.ID).Update(ctx, db.Values{
		"app_authentication_secret":         nil,
		"app_authentication_last_step":      nil,
		"app_authentication_recovery_codes": nil,
		"has_email_authentication":          false,
		"passkeys":                          nil,
	})

	return err
}

//#endregion users-and-access/mfa/5
