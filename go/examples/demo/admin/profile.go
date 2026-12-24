package admin

import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/schema"

	"demo/models"
	"demo/policies"
)

// Profile is what the profile page edits of the logged-in staff member.
type Profile struct {
	Name            string  `json:"name"`
	Email           string  `json:"email"`
	CurrentPassword *string `json:"current_password"`
	// Avatar is the round portrait beside their articles, on the public
	// disk.
	Avatar *string `json:"avatar"`
	// Bio is the few lines that the website prints under their articles.
	Bio *string `json:"bio"`
	// Locale is the language the panel speaks to them.
	Locale string `json:"locale"`
}

// ProfilePage is a staff member's own profile, which leads the user menu: a
// schema page that reads it in its mount and writes it in its submit, with
// the tokens and the AI clients that act as them, below which the panel
// offers to change the password.
func ProfilePage() *halogen.Page[Profile, models.User] {
	return halogen.NewPage[Profile]("Profile", policies.ViewPanel).
		Form(func(p *Profile) *form.Form {
			return form.New(
				// Each section beside its heading, as the panel's own on this page.
				form.NewSection("Account").Aside().Columns(2).Schema(
					form.NewTextInput(&p.Name).Required().MaxLength(255),
					form.NewTextInput(&p.Email).Email().Required().MaxLength(255),
					form.NewTextInput(&p.CurrentPassword).Password().CurrentPassword().Revealable().HelperText("Needed to change your email address."),
				),
				form.NewSection("About you").Aside().Schema(
					// The staff form's portrait: a square that the editor crops
					// round.
					form.NewFileUpload(&p.Avatar).
						Label("Portrait").
						Avatar().
						CircleCropper().
						Disk("public").
						Directory("avatars").
						Visibility(schema.FileVisibilityPublic).
						MaxSize(1024),
					form.NewTextarea(&p.Bio).Rows(3).MaxLength(500).HelperText("Printed under your articles."),
					form.NewRadio(&p.Locale).
						Label("Language").
						Options(form.Option("en", ownName("English")), form.Option("vi", ownName("Tiếng Việt"))).
						Required().
						Inline(),
				),
				// The tokens with which a staff member's AI clients, such as
				// Claude Code, work in the newsroom as them, and the clients that
				// they connected.
				form.NewAIAccess(),
			)
		}).
		MountFunc(func(_ context.Context, user *models.User) (*Profile, error) {
			return &Profile{Name: user.Name, Email: user.Email, Avatar: user.Avatar, Bio: user.Bio, Locale: user.Locale}, nil
		}).
		SubmitFunc(func(ctx context.Context, user *models.User, profile Profile) (*halogen.Notification, error) {
			if err := requestAddress(ctx, user, profile); err != nil {
				return nil, err
			}
			values := db.Values{"name": profile.Name, "avatar": profile.Avatar, "bio": profile.Bio, "locale": profile.Locale}
			if err := model.Update(ctx, user, values); err != nil {
				return nil, err
			}

			return halogen.NewNotification("Profile saved.").Status(schema.StatusSuccess), nil
		})
}

// ownName names a language as a value of its label, which no translation
// replaces: a reader finds their language by its own name.
func ownName(language string) i18n.Label {
	return i18n.LabelWith(":language", "language", language)
}
