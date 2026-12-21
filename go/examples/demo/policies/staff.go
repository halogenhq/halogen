package policies

import (
	"context"

	"go.laravel.com/auth"

	"demo/models"

	"halogenhq.dev/halogen/ability"
)

// ViewAnyStaff lets the staff but moderators list their colleagues.
var ViewAnyStaff = ability.New("UserPolicy", "view_any", func(ctx context.Context, user *models.User) error {
	if user.Role == models.RoleModerator {
		return auth.Deny(models.Records.Message(ctx, "refusals.no_staff_list"))
	}

	return nil
})

// ViewStaffMember lets the staff but moderators open a colleague's record.
var ViewStaffMember = ability.NewRecord("UserPolicy", "view", func(_ context.Context, user *models.User, _ *models.User) error {
	return auth.Allow(user.Role != models.RoleModerator)
})

// DeleteOwnAccount refuses everyone in the newsroom their own account's
// deletion: an admin closes a staff account from the Staff list, and a
// freelance writer deletes theirs in the portal.
var DeleteOwnAccount = ability.New("AdminPolicy", "delete_own_account", func(ctx context.Context, user *models.User) error {
	if user.Role == models.RoleContributor {
		return auth.Deny(models.Records.Message(ctx, "refusals.delete_account_in_portal"))
	}

	return auth.Deny(models.Records.Message(ctx, "refusals.admins_close_staff_accounts"))
})

// InviteStaff lets admins add a colleague, whom the panel invites to set
// their own password.
var InviteStaff = ability.New("AdminPolicy", "invite_staff", func(_ context.Context, user *models.User) error { return auth.Allow(user.IsAdmin()) })

// AssignRole lets admins choose a new colleague's role, which is author for
// anyone else.
var AssignRole = ability.New("UserPolicy", "assign_role", func(ctx context.Context, user *models.User) error {
	if user.IsAdmin() {
		return nil
	}

	return auth.Deny(models.Records.Message(ctx, "refusals.admins_choose_role"))
})

// UpdateStaffMember lets admins edit anyone, editors anyone but an admin,
// and a writer their own record.
var UpdateStaffMember = ability.NewRecord("UserPolicy", "update", func(ctx context.Context, user *models.User, member *models.User) error {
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
})

// RevokeAIAccess lets admins see and revoke a colleague's AI access from
// their Staff page: the personal access tokens and the AI clients that act as
// them, such as a token that a contributor forgot. Staff manage their own on
// their profile.
var RevokeAIAccess = ability.NewRecord("UserPolicy", "revoke_ai_access", func(ctx context.Context, user *models.User, member *models.User) error {
	switch {
	case member.ID == user.ID:
		return auth.Deny(models.Records.Message(ctx, "refusals.manage_on_profile"))
	case user.IsAdmin():
		return nil
	}

	return auth.Deny(models.Records.Message(ctx, "refusals.admins_revoke_ai"))
})

// ViewAccess lets the admins, who change roles, see what a colleague's role
// may do on their Access page before they change it.
var ViewAccess = ability.NewRecord("UserPolicy", "view_access", func(ctx context.Context, user *models.User, _ *models.User) error {
	if user.IsAdmin() {
		return nil
	}

	return auth.Deny(models.Records.Message(ctx, "refusals.admins_see_access"))
})

// ManageAPITokens lets admins see and rotate the staff's tokens of the
// magazine's own API, such as a departing writer's.
var ManageAPITokens = ability.New("UserPolicy", "manage_api_tokens", func(ctx context.Context, user *models.User) error {
	if user.IsAdmin() {
		return nil
	}

	return auth.Deny(models.Records.Message(ctx, "refusals.admins_manage_tokens"))
})

// DeleteStaffMember lets admins delete a colleague, never themselves.
var DeleteStaffMember = ability.NewRecord("UserPolicy", "delete", func(ctx context.Context, user *models.User, member *models.User) error {
	switch {
	case member.ID == user.ID:
		return auth.Deny(models.Records.Message(ctx, "refusals.cant_delete_yourself"))
	case user.Role == models.RoleAdmin:
		return nil
	}

	return auth.Deny(models.Records.Message(ctx, "refusals.admins_delete_staff"))
})
