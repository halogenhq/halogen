package admin

import (
	"context"
	"crypto/rand"
	"fmt"
	"strings"

	laravelauth "go.laravel.com/auth"
	"go.laravel.com/auth/social"
	"go.laravel.com/db"
	"go.laravel.com/hash"
	"go.laravel.com/mail"
	"go.laravel.com/model"
	"go.laravel.com/urls"
	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/auth"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/tenancy"

	"demo/models"
)

// Portal admits writers to the titles they work for after verifying their addresses.
func Portal() *halogen.Panel[models.User] {
	return halogen.NewPanel("write", func(_ context.Context, user *models.User) error { return laravelauth.Allow(user.Role.IsWriter()) }).
		Renderer(react.New()).Locale("vi").Translations("vi", vi).Tenant[models.Publication]().
		Registration(auth.NewRegistration(signUpForm, registerContributor)).EmailVerification()
}

type byline struct {
	Name  string `json:"name"`
	Email string `json:"email"`
}

func signUpForm(p *byline) *form.Form {
	return form.New(
		form.NewCallout("Cộng tác viết bài").Description("Sau khi bạn xác minh địa chỉ email, biên tập viên sẽ thêm bạn vào các ấn phẩm mà bạn viết cho.").Status(halogen.StatusInfo),
		form.NewTextInput(&p.Name).Label("Họ và tên").Required().MaxLength(255).Autocomplete(schema.AutocompleteName).Autofocus().HelperText("Tên in dưới các bài viết của bạn."),
		form.NewTextInput(&p.Email).Label("Địa chỉ email").Email().Required().MaxLength(255).Autocomplete(schema.AutocompleteUsername),
	).Columns(1)
}

func registerContributor(ctx context.Context, data byline, password string) (*models.User, error) {
	email := strings.ToLower(strings.TrimSpace(data.Email))
	if err := availableAddress(ctx, email); err != nil {
		return nil, err
	}
	digest, err := hash.Make(ctx, password)
	if err != nil {
		return nil, err
	}
	user := &models.User{Name: data.Name, Email: email, Password: digest, Locale: "vi", Role: models.RoleContributor}
	if err := model.Create(ctx, user); err != nil {
		return nil, err
	}
	return user, nil
}

func availableAddress(ctx context.Context, email string) error {
	taken, err := model.Query[models.User]().WhereEq("email", email).Exists(ctx)
	if err != nil {
		return err
	}
	if taken {
		return &web.InputError{Fields: validation.Errors{{Field: "email", Messages: []string{"The email has already been taken."}}}}
	}
	return nil
}

func requestAddress(ctx context.Context, user *models.User, profile Profile) error {
	if profile.Email == user.Email {
		return nil
	}
	if profile.CurrentPassword == nil || *profile.CurrentPassword == "" {
		return &web.InputError{Fields: validation.Errors{{Field: "current_password", Messages: []string{"The current password field is required."}}}}
	}
	if err := availableAddress(ctx, profile.Email); err != nil {
		return err
	}
	return auth.RequestEmailChange(ctx, user, profile.Email)
}

func staffGitHub(ctx context.Context, profile *social.Profile) (*models.User, error) {
	email := profile.VerifiedEmail()
	if email == "" {
		return nil, nil
	}
	return (laravelauth.ModelUsers[models.User]{}).FindForLogin(ctx, email)
}

// ChangeRole lets an admin change a colleague's access after confirming their identity.
type ChangeRole struct{}

// RoleChange holds the selected role.
type RoleChange struct {
	Role models.Role `json:"role"`
}

// Definition opens the modal on the colleague's current role.
func (ChangeRole) Definition(d *action.Definition[models.User, RoleChange]) *action.Definition[models.User, RoleChange] {
	return d.Icon("shield-user").Schema(func(p *RoleChange) []form.Component {
		return []form.Component{form.NewSelect(&p.Role).EnumOptions(roles...).Required()}
	}).
		FillFunc(func(_ context.Context, member *models.User) (RoleChange, error) { return RoleChange{member.Role}, nil }).
		ModalHeading("Change their role").ModalDescription("Their role decides what they can open and change in the panel.").
		ModalSubmitActionLabel("Change role").ModalIcon("shield-user").ModalWidth(schema.WidthMD).RequiresPasswordConfirmation()
}

// Authorize keeps admins from changing their own role.
func (ChangeRole) Authorize(_ context.Context, user, member *models.User) error {
	return laravelauth.Allow(user.IsAdmin() && user.ID != member.ID)
}

// Handle saves the role if it changed.
func (ChangeRole) Handle(ctx context.Context, member, _ *models.User, input RoleChange) (*action.Result, error) {
	if input.Role == member.Role {
		return nil, web.Errorf(409, "%s already has this role.", member.Name)
	}
	return action.Success("Role changed."), model.Update(ctx, member, db.Values{"role": input.Role})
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
	return d.Label("Invite staff").Icon("user-plus").SlideOver().ModalSubmitActionLabel("Send invitations").
		Schema(func(p *invitations) []form.Component {
			return []form.Component{form.NewRepeater(&p.Staff).Schema(func(i *invitee) []form.Component {
				return []form.Component{
					form.NewTextInput(&i.Name).Required().MaxLength(255),
					form.NewTextInput(&i.Email).Email().Required().MaxLength(255),
					form.NewSelect(&i.Role).EnumOptions(roles...).Required().Default(models.RoleAuthor),
				}
			}).Columns(2).ItemLabel(func(i *invitee) *string { return &i.Name }).AddActionLabel("Add a colleague").MinItems(1).MaxItems(10)}
		}).RequiresPasswordConfirmation()
}

// Authorize reserves invitations for admins.
func (InviteStaff) Authorize(_ context.Context, user *models.User) error {
	if !user.IsAdmin() {
		return laravelauth.Deny("Only admins invite staff.")
	}
	return nil
}

// Handle checks the whole group before creating any account in the panel transaction.
func (InviteStaff) Handle(ctx context.Context, _ *models.User, input invitations) (*action.Result, error) {
	title, ok := tenancy.Key[int64](ctx)
	if !ok {
		return nil, web.Errorf(404, "No publication")
	}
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
			invalid.Add(fmt.Sprintf("staff.%d.email", i), "This colleague already has an account.")
		}
		seen[address] = true
	}
	if len(invalid) > 0 {
		return nil, &web.InputError{Fields: invalid}
	}
	for _, person := range input.Staff.V {
		password, err := hash.Make(ctx, rand.Text())
		if err != nil {
			return nil, err
		}
		user := &models.User{Name: person.Name, Email: person.Email, Password: password, Role: person.Role}
		if err := model.Create(ctx, user); err != nil {
			return nil, err
		}
		if err := model.Attach(ctx, user, "publications", title); err != nil {
			return nil, err
		}
		if err := mail.To(user).Queue(ctx, Invitation{person.Name, person.Role.Label(), urls.To(ctx, "/admin/forgot-password")}); err != nil {
			return nil, err
		}
	}
	if len(input.Staff.V) == 1 {
		return action.Success("1 colleague invited."), nil
	}
	return action.Success(fmt.Sprintf("%d colleagues invited.", len(input.Staff.V))), nil
}

// Invitation directs a colleague to choose a password through the panel's reset page.
type Invitation struct{ Name, Role, URL string }

// Build returns the invitation to the magazine.
func (m Invitation) Build() mail.Message {
	return mail.Message{Subject: "You're invited to The Forge's panel", Text: fmt.Sprintf("Hi %s,\n\nYou join The Forge as %s. Set your password at %s with this address, then log in.", m.Name, strings.ToLower(m.Role), m.URL)}
}
