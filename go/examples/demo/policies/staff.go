package policies

import (
	"context"

	"go.laravel.com/auth"

	"demo/models"
)

// ViewAnyStaff lets the staff but moderators list their colleagues.
func ViewAnyStaff() auth.Ability[models.User] {
	return func(ctx context.Context, user *models.User) error {
		if user.Role == models.RoleModerator {
			return auth.Deny(models.Records.Message(ctx, "refusals.no_staff_list"))
		}

		return nil
	}
}

// ViewStaffMember lets the staff but moderators open a colleague's record.
func ViewStaffMember(*models.User) auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		return auth.Allow(user.Role != models.RoleModerator)
	}
}

// InviteStaff lets admins add a colleague, whom the panel invites to set
// their own password.
func InviteStaff() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error { return auth.Allow(user.IsAdmin()) }
}

// AssignRole lets admins choose a new colleague's role, which is author for
// anyone else.
func AssignRole() auth.Ability[models.User] {
	return func(ctx context.Context, user *models.User) error {
		if user.IsAdmin() {
			return nil
		}

		return auth.Deny(models.Records.Message(ctx, "refusals.admins_choose_role"))
	}
}

// UpdateStaffMember lets admins edit anyone, editors anyone but an admin,
// and a writer their own record.
func UpdateStaffMember(member *models.User) auth.Ability[models.User] {
	return func(ctx context.Context, user *models.User) error {
		switch {
		case user.Role == models.RoleAdmin:
			return nil
		case user.Role == models.RoleEditor && member.Role != models.RoleAdmin:
			return nil
		case user.Role == models.RoleEditor:
			return auth.Deny(models.Records.Message(ctx, "refusals.admins_edit_admins"))
		case user.Role.IsWriter() && member.ID == user.ID:
			return nil
		}

		return auth.Deny(models.Records.Message(ctx, "refusals.cant_edit_staff"))
	}
}

// RevokeAIAccess lets admins see and revoke a colleague's AI access from
// their Staff page: the personal access tokens and the AI clients that act as
// them, such as a token that a contributor forgot. Staff manage their own on
// their profile.
func RevokeAIAccess(member *models.User) auth.Ability[models.User] {
	return func(ctx context.Context, user *models.User) error {
		switch {
		case member.ID == user.ID:
			return auth.Deny(models.Records.Message(ctx, "refusals.manage_on_profile"))
		case user.IsAdmin():
			return nil
		}

		return auth.Deny(models.Records.Message(ctx, "refusals.admins_revoke_ai"))
	}
}

// ManageAPITokens lets admins see and rotate the staff's tokens of the
// magazine's own API, such as a departing writer's.
func ManageAPITokens() auth.Ability[models.User] {
	return func(ctx context.Context, user *models.User) error {
		if user.IsAdmin() {
			return nil
		}

		return auth.Deny(models.Records.Message(ctx, "refusals.admins_manage_tokens"))
	}
}

// DeleteStaffMember lets admins delete a colleague, never themselves.
func DeleteStaffMember(member *models.User) auth.Ability[models.User] {
	return func(ctx context.Context, user *models.User) error {
		switch {
		case member.ID == user.ID:
			return auth.Deny(models.Records.Message(ctx, "refusals.cant_delete_yourself"))
		case user.Role == models.RoleAdmin:
			return nil
		}

		return auth.Deny(models.Records.Message(ctx, "refusals.admins_delete_staff"))
	}
}
