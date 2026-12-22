package models

//#region users-and-access/profile/email-change-2
import (
	"context"

	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/model"
)

// ChangeEmail saves the address and its verification time together.
func (u *User) ChangeEmail(ctx context.Context, email string) error {
	return model.Update(ctx, u, db.Values{"email": email, "email_verified_at": date.Now(ctx)})
}

//#endregion users-and-access/profile/email-change-2

//#region users-and-access/impersonation/1

// CanImpersonate lets an admin see the panel as a colleague sees it.
func (u *User) CanImpersonate() bool {
	return u.Role == RoleAdmin
}

//#endregion users-and-access/impersonation/1

//#region users-and-access/impersonation/can-be-impersonated

// CanBeImpersonated lets an admin act as the staff alone.
func (u *User) CanBeImpersonated() bool {
	return u.Role == RoleStaff
}

//#endregion users-and-access/impersonation/can-be-impersonated
