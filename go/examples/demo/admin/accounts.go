package admin

import (
	"context"
	"crypto/rand"
	"fmt"
	"regexp"
	"slices"
	"strings"

	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/hash"
	"go.laravel.com/lang"
	"go.laravel.com/mail"
	"go.laravel.com/model"
	"go.laravel.com/urls"
	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/tenancy"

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
		return &web.InputError{Fields: validation.Errors{{Field: "email", Messages: []string{lang.Get(ctx, "The email has already been taken.")}}}}
	}
	return nil
}

func requestAddress(ctx context.Context, user *models.User, profile Profile) error {
	if profile.Email == user.Email {
		return nil
	}
	if err := accounts.RequirePasswordConfirmation(ctx); err != nil {
		return err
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
	return d.PastLabel("Changed their role").Icon(schema.IconShieldUser).Schema(func(p *RoleChange) []form.Component {
		return []form.Component{form.NewSelect(&p.Role).EnumOptions(roles...).Required()}
	}).
		FillFunc(func(_ context.Context, member *models.User) (RoleChange, error) { return RoleChange{member.Role}, nil }).
		ModalHeading("Change their role").
		ModalSubmitActionLabel("Change role").ModalIcon(schema.IconShieldUser).ModalWidth(schema.WidthMD).RequiresPasswordConfirmation()
}

// Authorize keeps admins from changing their own role.
func (ChangeRole) Authorize(_ context.Context, user, member *models.User) error {
	return auth.Allow(user.IsAdmin() && user.ID != member.ID)
}

// Handle saves the role if it changed.
func (ChangeRole) Handle(ctx context.Context, member, _ *models.User, input RoleChange) (*action.Result, error) {
	if input.Role == member.Role {
		return nil, web.Errorf(409, "%s", lang.Get(ctx, ":name already has this role", "name", member.Name))
	}
	return action.Success(lang.Get(ctx, "Role changed")), model.Update(ctx, member, db.Values{"role": input.Role})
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

const invitedTogether = 10

// Definition collects the staff who join this title together.
func (InviteStaff) Definition(d *action.Definition[struct{}, invitations]) *action.Definition[struct{}, invitations] {
	return d.Label("Invite staff").PastLabel("Invited staff").Icon(schema.IconUserPlus).SlideOver().ModalSubmitActionLabel("Send invitations").
		Schema(func(p *invitations) []form.Component {
			return []form.Component{form.NewRepeater(&p.Staff).Schema(func(i *invitee) []form.Component {
				return []form.Component{
					form.NewTextInput(&i.Name).Required().MaxLength(255),
					// A pasted list of addresses is longer than one.
					form.NewTextInput(&i.Email).Email().Required().Rules(rule.Max(255)),
					form.NewSelect(&i.Role).EnumOptions(roles...).Required().Default(models.RoleAuthor),
				}
			}).Columns(2).ItemLabel(func(i *invitee) *string { return &i.Name }).AddActionLabel("Add a colleague").
				HelperText("Paste several addresses into one field, and each gets a row of its own.").
				MinItems(1).MaxItems(invitedTogether).LiveOnBlur().AfterStateUpdated(spreadAddresses(p))}
		}).RequiresPasswordConfirmation()
}

var addressSeparator = regexp.MustCompile("[,;]")

// spreadAddresses gives each address of a list pasted from a mail, as in
// "Ana Lim <ana@example.com>, minh@example.com", a row of its own, in place
// of the blank ones. The last row keeps what there is no room for.
func spreadAddresses(p *invitations) func(context.Context, *form.State) error {
	return func(_ context.Context, state *form.State) error {
		staff := state.Items(&p.Staff.V)
		pasted := slices.IndexFunc(staff, func(row *invitee) bool { return strings.ContainsAny(row.Email, ",;<") })
		if pasted < 0 {
			return nil
		}
		room := invitedTogether - len(staff)
		for _, row := range staff {
			if row.Name == "" && row.Email == "" {
				state.RemoveItem(row)
				room++
			}
		}
		addresses := addressSeparator.Split(staff[pasted].Email, max(1, room+1))
		addresses = slices.DeleteFunc(addresses, func(address string) bool { return strings.TrimSpace(address) == "" })
		for i, address := range addresses {
			if i == 0 {
				fillRow(state, staff[pasted], address)
			} else if row, ok := state.AddItem(&p.Staff.V); ok {
				fillRow(state, row, address)
			}
		}
		return nil
	}
}

func fillRow(state *form.State, row *invitee, address string) {
	address = strings.TrimSpace(address)
	if name, email, ok := strings.Cut(address, "<"); ok && strings.HasSuffix(email, ">") && !strings.ContainsAny(name, ",;") {
		address = strings.TrimSuffix(email, ">")
		if name = strings.Trim(name, ` "`); name != "" && row.Name == "" {
			state.Set(&row.Name, name)
		}
	}
	state.Set(&row.Email, address)
}

// Authorize reserves invitations for admins.
func (InviteStaff) Authorize(ctx context.Context, user *models.User) error {
	if !user.IsAdmin() {
		return auth.Deny(lang.Get(ctx, "Only admins invite staff"))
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
			invalid.Add(fmt.Sprintf("staff.%d.email", i), lang.Get(ctx, "Already has an account"))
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
	return action.Success(lang.Choice(ctx, len(input.Staff.V), ":count colleague invited", ":count colleagues invited")), nil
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
	text := lang.Get(ctx, "Hi :name,\n\nYou join The Forge's staff as :role. Set your password at :link with this address, then log in.", "name", colleague.Name, "role", lang.Get(ctx, colleague.Role.Label()), "link", link)

	return colleague, mail.To(colleague).Queue(ctx, Invitation{Subject: lang.Get(ctx, "You're invited to The Forge's panel"), Text: text, URL: link})
}

// Invitation directs a colleague to choose a password through the panel's
// reset page, at URL.
type Invitation struct{ Subject, Text, URL string }

// Build returns the invitation to the magazine.
func (m Invitation) Build(context.Context) mail.Message {
	return mail.Message{Subject: m.Subject, Text: m.Text}
}
