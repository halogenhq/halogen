package policies

import (
	"context"

	"go.laravel.com/auth"

	"demo/models"
)

// UserPolicy says who keeps the staff's accounts.
type UserPolicy struct{}

// Users is the staff's policy.
var Users UserPolicy

// ViewAny lets the staff but moderators list their colleagues.
func (UserPolicy) ViewAny() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		if user.Role == models.RoleModerator {
			return auth.Deny("Moderators have no staff list.")
		}

		return nil
	}
}

// View lets the staff but moderators open a colleague's record.
func (UserPolicy) View(*models.User) auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		return auth.Allow(user.Role != models.RoleModerator)
	}
}

// InviteStaff lets admins add a colleague, whom the panel invites to set
// their own password.
func (AdminPolicy) InviteStaff() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error { return auth.Allow(user.IsAdmin()) }
}

// AssignRole lets admins choose a new colleague's role, which is author for
// anyone else.
func (UserPolicy) AssignRole() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		if user.IsAdmin() {
			return nil
		}

		return auth.Deny("Only admins choose a role.")
	}
}

// Update lets admins edit anyone, editors anyone but an admin,
// and a writer their own record.
func (UserPolicy) Update(member *models.User) auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		switch {
		case user.Role == models.RoleAdmin:
			return nil
		case user.Role == models.RoleEditor && member.Role != models.RoleAdmin:
			return nil
		case user.Role == models.RoleEditor:
			return auth.Deny("Only admins edit another admin.")
		case user.Role.IsWriter() && member.ID == user.ID:
			return nil
		}

		return auth.Deny("You can't edit staff.")
	}
}

// RevokeAIAccess lets admins see and revoke a colleague's AI access from
// their Staff page: the personal access tokens and the AI clients that act as
// them, such as a token that a contributor forgot. Staff manage their own on
// their profile.
func (UserPolicy) RevokeAIAccess(member *models.User) auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		switch {
		case member.ID == user.ID:
			return auth.Deny("Manage your own on your profile.")
		case user.IsAdmin():
			return nil
		}

		return auth.Deny("Only admins revoke a colleague's AI access.")
	}
}

// ViewAccess lets the admins, who change roles, see what a colleague's role
// may do on their Access page before they change it.
func (UserPolicy) ViewAccess(*models.User) auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		if user.IsAdmin() {
			return nil
		}

		return auth.Deny("Only admins see what a role may do.")
	}
}

// ManageAPITokens lets admins see and rotate the staff's tokens of the
// magazine's own API, such as a departing writer's.
func (UserPolicy) ManageAPITokens() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		if user.IsAdmin() {
			return nil
		}

		return auth.Deny("Only admins manage API tokens.")
	}
}

// Delete lets admins delete a colleague, never themselves.
func (UserPolicy) Delete(member *models.User) auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		switch {
		case member.ID == user.ID:
			return auth.Deny("You can't delete yourself.")
		case user.Role == models.RoleAdmin:
			return nil
		}

		return auth.Deny("Only admins delete staff.")
	}
}
