package policies

import (
	"context"

	"go.laravel.com/auth"
	"go.laravel.com/lang"

	"demo/models"

	"halogenhq.dev/halogen/ability"
)

// ViewAnyStaff lets the staff but moderators list their colleagues.
var ViewAnyStaff = ability.New("UserPolicy", "view_any", func(ctx context.Context, user *models.User) error {
	if user.Role == models.RoleModerator {
		return auth.Deny(lang.Get(ctx, "Moderators have no staff list."))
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
		return auth.Deny(lang.Get(ctx, "A freelance writer deletes their account in the writers' portal."))
	}

	return auth.Deny(lang.Get(ctx, "An admin closes a staff account from the Staff list."))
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

	return auth.Deny(lang.Get(ctx, "Only admins choose a role."))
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
		return auth.Deny(lang.Get(ctx, "Only admins edit another admin."))
	case user.Role.IsWriter() && member.ID == user.ID:
		return nil
	}

	return auth.Deny(lang.Get(ctx, "You can't edit staff."))
})

// RevokeAIAccess lets admins see and revoke a colleague's AI access from
// their Staff page: the personal access tokens and the AI clients that act as
// them, such as a token that a contributor forgot. Staff manage their own on
// their profile.
var RevokeAIAccess = ability.NewRecord("UserPolicy", "revoke_ai_access", func(ctx context.Context, user *models.User, member *models.User) error {
	switch {
	case member.ID == user.ID:
		return auth.Deny(lang.Get(ctx, "Manage your own on your profile."))
	case user.IsAdmin():
		return nil
	}

	return auth.Deny(lang.Get(ctx, "Only admins revoke a colleague's AI access."))
})

// ViewAccess lets the admins, who change roles, see what a colleague's role
// may do on their Access page before they change it.
var ViewAccess = ability.NewRecord("UserPolicy", "view_access", func(ctx context.Context, user *models.User, _ *models.User) error {
	if user.IsAdmin() {
		return nil
	}

	return auth.Deny(lang.Get(ctx, "Only admins see what a role may do."))
})

// ManageAPITokens lets admins see and rotate the staff's tokens of the
// magazine's own API, such as a departing writer's.
var ManageAPITokens = ability.New("UserPolicy", "manage_api_tokens", func(ctx context.Context, user *models.User) error {
	if user.IsAdmin() {
		return nil
	}

	return auth.Deny(lang.Get(ctx, "Only admins manage API tokens."))
})

// DeleteStaffMember lets admins delete a colleague, never themselves.
var DeleteStaffMember = ability.NewRecord("UserPolicy", "delete", func(ctx context.Context, user *models.User, member *models.User) error {
	switch {
	case member.ID == user.ID:
		return auth.Deny(lang.Get(ctx, "You can't delete yourself."))
	case user.Role == models.RoleAdmin:
		return nil
	}

	return auth.Deny(lang.Get(ctx, "Only admins delete staff."))
})
