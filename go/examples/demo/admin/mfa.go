package admin

import (
	"context"

	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/hash"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"demo/admin/newsroom"
	"demo/models"
)

func hasSecondFactor(u *models.User) bool {
	return u.AppAuthenticationSecret != nil || u.HasEmailAuthentication || (u.Passkeys != nil && len(u.Passkeys.V) > 0)
}

func staffForm(u *models.User, in *StaffInput, profile ...form.Component) *form.Form {
	// A new password is saved on its own, without the profile changes that are still being made.
	password := form.NewSection(newsroom.Words.Label("staff.password")).Description(newsroom.Words.Label("staff.password_help")).
		FooterActions(action.NewSaveSectionAction()).Schema(
		form.NewTextInput(&u.Password).Password().Revealable().MinLength(8).Rules(hash.Password).Confirmed(),
		form.NewTextInput(&in.PasswordConfirmation).Label(newsroom.Words.Label("staff.confirm_password")).Password(),
	)
	secondFactor := form.NewSection(newsroom.Words.Label("staff.mfa")).Description(newsroom.Words.Label("staff.mfa_help")).Icon(schema.IconShieldCheck).
		HiddenOn(schema.OperationCreate).Schema(
		entries.NewComputedTextEntry("multi_factor_authentication", func(_ context.Context, u *models.User) any { return hasSecondFactor(u) }).
			Label(newsroom.Words.Label("staff.second_factor")).Badge().Labels(table.ValueLabel(true, newsroom.Words.Label("staff.mfa_set_up")), table.ValueLabel(false, newsroom.Words.Label("staff.mfa_not_set_up"))).
			Colors(table.ValueColor(true, schema.ColorSuccess), table.ValueColor(false, schema.ColorWarning)),
	)
	// A person's settings read down a list of tabs: who they are, how they
	// log in and the sections they cover, whose count follows the boxes as
	// they are ticked.
	return form.New(form.NewTabs().
		Vertical().
		Tab(form.NewTab(newsroom.Words.Label("staff.profile")).Icon(schema.IconUser).Schema(profile...)).
		Tab(form.NewTab(newsroom.Words.Label("staff.security")).Icon(schema.IconKeyRound).HiddenOn(schema.OperationCreate).Schema(password, apiAccess(u), secondFactor)).
		Tab(form.NewTab(newsroom.Words.Label("staff.beats")).Icon(schema.IconFolder).BadgeCount(&u.Categories).Schema(
			form.NewBelongsToManyCheckboxList(&u.Categories, "name").
				Label(newsroom.Words.Label("staff.beats")).
				HelperText(newsroom.Words.Label("staff.beats_help")).
				Searchable().
				Columns(2),
		)))
}

// ResetMultiFactorAuthentication helps a colleague who lost their device and recovery codes.
type ResetMultiFactorAuthentication struct{}

// Definition offers the reset only for a colleague who has a second factor.
func (ResetMultiFactorAuthentication) Definition(d *action.Definition[models.User, struct{}]) *action.Definition[models.User, struct{}] {
	return d.Label(newsroom.Words.Label("staff.reset_mfa")).Icon(schema.IconShieldOff).Color(schema.ColorDanger).
		RequiresConfirmation().ModalDescription(newsroom.Words.Label("staff.reset_mfa_description")).VisibleFunc(hasSecondFactor)
}

// Authorize requires an admin other than the affected staff member.
func (ResetMultiFactorAuthentication) Authorize(ctx context.Context, user, member *models.User) error {
	if user.ID == member.ID {
		return auth.Deny(models.Records.Message(ctx, "refusals.manage_on_profile"))
	}
	if !user.IsAdmin() {
		return auth.Deny(models.Records.Message(ctx, "refusals.admins_reset_mfa"))
	}
	return nil
}

// Handle removes the colleague's factors together.
func (ResetMultiFactorAuthentication) Handle(ctx context.Context, member, _ *models.User, _ struct{}) (*action.Result, error) {
	_, err := model.Query[models.User]().WhereEq("id", member.ID).Update(ctx, db.Values{
		"app_authentication_secret": nil, "app_authentication_last_step": nil, "app_authentication_recovery_codes": nil,
		"has_email_authentication": false, "passkeys": nil,
	})
	if err != nil {
		return nil, err
	}
	return action.Success(newsroom.Words.MessageWith(ctx, "staff.mfa_reset", map[string]string{"name": member.Name})), nil
}
