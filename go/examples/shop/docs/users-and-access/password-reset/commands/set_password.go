// Package commands holds the command of docs/users/password-reset.md.
package commands

//#region users-and-access/password-reset/set-password
import (
	"context"

	laravel "go.laravel.com"
	"go.laravel.com/console"
	"go.laravel.com/db"
	"go.laravel.com/hash"
	"go.laravel.com/model"

	"shop/models"
)

// SetPassword sets the password of a user who can't sign in.
type SetPassword struct{}

// Name is the command's name.
func (*SetPassword) Name() string { return "user:password" }

// Description is the command's line in the list of commands.
func (*SetPassword) Description() string { return "Set the password of a user who can't sign in" }

// Arguments names the user.
func (*SetPassword) Arguments() []laravel.Argument {
	return []laravel.Argument{{Name: "email", Description: "The email address of the user", Required: true}}
}

// Run asks for the password, and saves its hash.
func (*SetPassword) Run(ctx context.Context, c *console.Console) error {
	user, err := model.Query[models.User]().Where("email", "=", c.Args[0]).FirstOrFail(ctx)
	if err != nil {
		return err
	}
	password, err := c.Secret(ctx, "New password", console.Required())
	if err != nil {
		return err
	}
	hashed, err := hash.Make(ctx, password)
	if err != nil {
		return err
	}
	if err := model.Update(ctx, &user, db.Values{"password": hashed}); err != nil {
		return err
	}
	c.Successf("%s may sign in with the new password.", user.Email)

	return nil
}

//#endregion users-and-access/password-reset/set-password
