package admin

//#region users-and-access/social-login/3
import (
	"context"

	"go.laravel.com/auth"
	"go.laravel.com/auth/social"

	"shop/models"
)

func findStaff(ctx context.Context, profile *social.Profile) (*models.User, error) {
	email := profile.VerifiedEmail()
	if email == "" {
		return nil, nil
	}
	return (auth.ModelUsers[models.User]{}).FindForLogin(ctx, email)
}

//#endregion users-and-access/social-login/3
