package admin

import (
	"context"
	"crypto/rand"
	"fmt"
	"strings"

	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/hash"
	"go.laravel.com/mail"
	"go.laravel.com/model"
	"go.laravel.com/urls"
	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/tenancy"

	"demo/admin/newsroom"
	"demo/models"
)

// AvailableAddress refuses email, a new account's or a new address of an
// account, when an account has it already.
func AvailableAddress(ctx context.Context, email string) error {
	taken, err := model.Query[models.User]().WhereEq("email", email).Exists(ctx)
	if err != nil {
		return err
	}
	if taken {
		return &web.InputError{Fields: validation.Errors{{Field: "email", Messages: []string{newsroom.Words.Message(ctx, "profile.email_taken")}}}}
	}
	return nil
}

func requestAddress(ctx context.Context, user *models.User, profile Profile) error {
	if profile.Email == user.Email {
		return nil
	}
	if profile.CurrentPassword == nil || *profile.CurrentPassword == "" {
		return &web.InputError{Fields: validation.Errors{{Field: "current_password", Messages: []string{newsroom.Words.Message(ctx, "profile.current_password_required")}}}}
	}
	if err := AvailableAddress(ctx, profile.Email); err != nil {
		return err
	}
	return accounts.RequestEmailChange(ctx, user, profile.Email)
}

// ChangeRole lets an admin change a colleague's access after confirming their identity.
type ChangeRole struct{}

// RoleChange holds the selected role.
type RoleChange struct {
	Role models.Role `json:"role"`
}

// Definition opens the modal on the colleague's current role.
func (ChangeRole) Definition(d *action.Definition[models.User, RoleChange]) *action.Definition[models.User, RoleChange] {
	return d.Icon(schema.IconShieldUser).Schema(func(p *RoleChange) []form.Component {
		return []form.Component{form.NewSelect(&p.Role).EnumOptions(roles...).Required()}
	}).
		FillFunc(func(_ context.Context, member *models.User) (RoleChange, error) { return RoleChange{member.Role}, nil }).
		ModalHeading(newsroom.Words.Label("staff.change_role_heading")).ModalDescription(newsroom.Words.Label("staff.change_role_description")).
		ModalSubmitActionLabel(newsroom.Words.Label("staff.change_role")).ModalIcon(schema.IconShieldUser).ModalWidth(schema.WidthMD).RequiresPasswordConfirmation()
}

// Authorize keeps admins from changing their own role.
func (ChangeRole) Authorize(_ context.Context, user, member *models.User) error {
	return auth.Allow(user.IsAdmin() && user.ID != member.ID)
}

// Handle saves the role if it changed.
func (ChangeRole) Handle(ctx context.Context, member, _ *models.User, input RoleChange) (*action.Result, error) {
	if input.Role == member.Role {
		return nil, web.Errorf(409, "%s", newsroom.Words.MessageWith(ctx, "staff.already_has_role", map[string]string{"name": member.Name}))
	}
	return action.Success(newsroom.Words.Message(ctx, "staff.role_changed")), model.Update(ctx, member, db.Values{"role": input.Role})
}

// InviteStaff invites a group of colleagues to the current title.
type InviteStaff struct{}

type invitee struct {
	Name  string      `json:"name"`
	Email string      `json:"email"`
	Role  models.Role `json:"role"`
}

type invitations struct {
	Staff db.JSON[[]invitee] `json:"staff"`
}

// Definition collects the staff who join this title together.
func (InviteStaff) Definition(d *action.Definition[struct{}, invitations]) *action.Definition[struct{}, invitations] {
	return d.Label(newsroom.Words.Label("settings.invite_staff")).Icon(schema.IconUserPlus).SlideOver().ModalSubmitActionLabel(newsroom.Words.Label("staff.send_invitations")).
		Schema(func(p *invitations) []form.Component {
			return []form.Component{form.NewRepeater(&p.Staff).Schema(func(i *invitee) []form.Component {
				return []form.Component{
					form.NewTextInput(&i.Name).Required().MaxLength(255),
					form.NewTextInput(&i.Email).Email().Required().MaxLength(255),
					form.NewSelect(&i.Role).EnumOptions(roles...).Required().Default(models.RoleAuthor),
				}
			}).Columns(2).ItemLabel(func(i *invitee) *string { return &i.Name }).AddActionLabel(newsroom.Words.Label("staff.add_colleague")).MinItems(1).MaxItems(10)}
		}).RequiresPasswordConfirmation()
}

// Authorize reserves invitations for admins.
func (InviteStaff) Authorize(ctx context.Context, user *models.User) error {
	if !user.IsAdmin() {
		return auth.Deny(models.Records.Message(ctx, "refusals.admins_invite"))
	}
	return nil
}

// Handle checks the whole group before creating any account in the panel transaction.
func (InviteStaff) Handle(ctx context.Context, _ *models.User, input invitations) (*action.Result, error) {
	var invalid validation.Errors
	seen := map[string]bool{}
	for i, person := range input.Staff.V {
		address := strings.ToLower(strings.TrimSpace(person.Email))
		input.Staff.V[i].Email = address
		exists, err := model.Query[models.User]().WhereEq("email", address).Exists(ctx)
		if err != nil {
			return nil, err
		}
		if seen[address] || exists {
			invalid.Add(fmt.Sprintf("staff.%d.email", i), newsroom.Words.Message(ctx, "staff.already_has_account"))
		}
		seen[address] = true
	}
	if len(invalid) > 0 {
		return nil, &web.InputError{Fields: invalid}
	}
	for _, person := range input.Staff.V {
		if _, err := invite(ctx, &models.User{Name: person.Name, Email: person.Email, Role: person.Role}); err != nil {
			return nil, err
		}
	}
	return action.Success(newsroom.Words.MessageCount(ctx, "staff.invited", len(input.Staff.V), nil)), nil
}

// Nobody knows the password of the new account: the invitee sets their own through the reset link.
func invite(ctx context.Context, colleague *models.User) (*models.User, error) {
	title, ok := tenancy.Key[int64](ctx)
	if !ok {
		return nil, web.Errorf(404, "No publication")
	}
	password, err := hash.Make(ctx, rand.Text())
	if err != nil {
		return nil, err
	}
	colleague.Password = password
	if err := model.Create(ctx, colleague); err != nil {
		return nil, err
	}
	if err := model.AttachTo(ctx, colleague, "publications", title); err != nil {
		return nil, err
	}

	// The colleague reads no language yet, so the mail is in the inviter's,
	// worded here since the queue builds it outside the request.
	link := urls.To(ctx, "/admin/forgot-password")
	text := newsroom.Words.MessageWith(ctx, "staff.invitation_text", map[string]string{
		"name": colleague.Name, "role": colleague.Role.Label().Message(ctx), "link": link,
	})

	return colleague, mail.To(colleague).Queue(ctx, Invitation{Subject: newsroom.Words.Message(ctx, "staff.invitation_subject"), Text: text, URL: link})
}

// Invitation directs a colleague to choose a password through the panel's
// reset page, at URL.
type Invitation struct{ Subject, Text, URL string }

// Build returns the invitation to the magazine.
func (m Invitation) Build() mail.Message {
	return mail.Message{Subject: m.Subject, Text: m.Text}
}
