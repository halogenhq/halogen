package admin

import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"demo/admin/newsroom"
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
	return halogen.NewPage[Profile](newsroom.Words.Label("menu.profile"), policies.ViewPanel).
		Form(func(p *Profile) *form.Form {
			return form.New(
				// Each section beside its heading, as the panel's own on this page.
				form.NewSection(newsroom.Words.Label("profile.account")).Aside().Schema(
					form.NewTextInput(&p.Name).Required().MaxLength(255),
					form.NewTextInput(&p.Email).Email().Required().MaxLength(255),
					form.NewTextInput(&p.CurrentPassword).Password().CurrentPassword().Hint(newsroom.Words.Label("profile.current_password_hint")),
				),
				form.NewSection(newsroom.Words.Label("profile.about_you")).Aside().Schema(
					// The staff form's portrait: a square that the editor crops
					// round.
					form.NewFileUpload(&p.Avatar).
						Label(newsroom.Words.Label("profile.portrait")).
						Avatar().
						CircleCropper().
						Disk("public").
						Directory("avatars").
						Visibility(schema.FileVisibilityPublic).
						MaxSize(1024),
					form.NewTextarea(&p.Bio).Rows(3).MaxLength(500).HelperText(newsroom.Words.Label("profile.bio_help")),
					form.NewRadio(&p.Locale).
						Label(newsroom.Words.Label("profile.language")).
						Options(form.Option("en", "English"), form.Option("vi", "Tiếng Việt")).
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

			return halogen.NewNotification(newsroom.Words.Label("profile.saved")).Status(schema.StatusSuccess), nil
		})
}
