package seeders

//#region tutorial/set-up/9
import (
	"context"
	"time"

	"go.laravel.com/hash"
	"go.laravel.com/model"

	"shop/models"
)

// members is the shop's team: an admin and one of the staff, who both log in
// with the password "password".
var members = []struct {
	name  string
	email string
	role  models.Role
}{
	{"Olivia Martin", "admin@example.com", models.RoleAdmin},
	{"Sam Rivera", "staff@example.com", models.RoleStaff},
}

func team(ctx context.Context) error {
	password, err := hash.Make(ctx, "password")
	if err != nil {
		return err
	}
	for _, member := range members {
		user := models.User{
			Name:            member.name,
			Email:           member.email,
			EmailVerifiedAt: new(time.Now()),
			Password:        password,
			Role:            member.role,
		}
		if err := model.Create(ctx, &user); err != nil {
			return err
		}
	}

	return nil
}

//#endregion tutorial/set-up/9
