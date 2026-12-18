package admin

import (
	"context"
	"errors"

	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/tenancy"

	"demo/admin/newsroom"
	"demo/models"
	"demo/policies"
)

// NewPublication is what a new title starts with.
type NewPublication struct {
	Name string `json:"name"`
	// Slug is the title's address in the panel, as /admin/anvil.
	Slug    string  `json:"slug"`
	Tagline *string `json:"tagline"`
}

// RegisterPublication is the page that launches a new title of the
// publisher, at the panel's /new, which the publication menu links to. Its
// submit creates the title, under the admins' ability, with the admin as its
// first member, and takes them there. A slug that another title has, or
// that one of the panel's own paths takes, is refused.
func RegisterPublication() *halogen.Page[NewPublication, models.User] {
	return halogen.NewPage[NewPublication](newsroom.Words.Label("publications.register"), policies.CreatePublication).
		Slug("new").
		SubmitLabel(newsroom.Words.Label("publications.register")).
		Form(func(p *NewPublication) *form.Form {
			return form.New(
				form.NewTextInput(&p.Name).Label(newsroom.Words.Label("publications.name")).Required().MaxLength(255),
				form.NewTextInput(&p.Slug).Label(newsroom.Words.Label("publications.slug")).Required().Rules(rule.AlphaDash).MaxLength(255).
					UniqueIn(func(t *models.Publication) *string { return &t.Slug }),
				form.NewTextInput(&p.Tagline).Label(newsroom.Words.Label("publications.tagline")).MaxLength(255).
					HelperText(newsroom.Words.Label("publications.tagline_help")),
			)
		}).
		SubmitFunc(func(ctx context.Context, user *models.User, data NewPublication) (*halogen.Notification, error) {
			// A slug that is one of the panel's own paths, such as new or
			// logout, would be shadowed by its route.
			if tenancy.IsReservedSlug(data.Slug) {
				var invalid validation.Errors
				invalid.Add("slug", newsroom.Words.Message(ctx, "publications.slug_reserved"))
				return nil, &web.InputError{Fields: invalid}
			}
			publication := models.Publication{Name: data.Name, Slug: data.Slug, Tagline: data.Tagline}
			if err := model.Create(ctx, &publication); err != nil {
				return nil, err
			}
			return nil, model.Attach(ctx, &publication, user)
		}).
		RedirectFunc(func(ctx context.Context, _ *models.User, data NewPublication) (string, error) {
			return tenancy.URL(ctx, &models.Publication{Slug: data.Slug})
		})
}

// PublicationProfile is what the profile edits of the current title.
type PublicationProfile struct {
	Name    string  `json:"name"`
	Tagline *string `json:"tagline"`
	// Logo is the title's logo on the public disk, which the publication
	// menu shows.
	Logo  *string `json:"logo"`
	Color *string `json:"color"`
}

// EditPublicationProfile is the current title's profile, at
// {publication}/publication beside the user's own profile, which the
// publication menu links to for the admins, whom the ability lets edit it:
// its name, its tagline, its logo and its accent.
func EditPublicationProfile() *halogen.Page[PublicationProfile, models.User] {
	return halogen.NewPage[PublicationProfile](newsroom.Words.Label("publications.profile"), policies.UpdatePublication).
		Slug("publication").
		Form(func(p *PublicationProfile) *form.Form {
			return form.New(
				form.NewTextInput(&p.Name).Label(newsroom.Words.Label("publications.name")).Required().MaxLength(255),
				form.NewTextInput(&p.Tagline).Label(newsroom.Words.Label("publications.tagline")).MaxLength(255).
					HelperText(newsroom.Words.Label("publications.tagline_help")),
				form.NewFileUpload(&p.Logo).Label(newsroom.Words.Label("publications.logo")).Image().Disk("public").Directory("publications").
					Visibility(schema.FileVisibilityPublic).MaxSize(512),
				form.NewColorPicker(&p.Color).Label(newsroom.Words.Label("publications.accent")).
					HelperText(newsroom.Words.Label("publications.accent_help")),
			)
		}).
		MountFunc(func(ctx context.Context, _ *models.User) (*PublicationProfile, error) {
			publication, err := currentPublication(ctx)
			if err != nil {
				return nil, err
			}
			return &PublicationProfile{Name: publication.Name, Tagline: publication.Tagline, Logo: publication.Logo, Color: publication.Color}, nil
		}).
		SubmitFunc(func(ctx context.Context, _ *models.User, profile PublicationProfile) (*halogen.Notification, error) {
			publication, err := currentPublication(ctx)
			if err != nil {
				return nil, err
			}
			values := db.Values{"name": profile.Name, "tagline": profile.Tagline, "logo": profile.Logo, "color": profile.Color}
			if err := model.Update(ctx, &publication, values); err != nil {
				return nil, err
			}
			return halogen.NewNotification(newsroom.Words.Label("publications.saved")).Status(schema.StatusSuccess), nil
		})
}

// The panel checked that the user belongs to it.
func currentPublication(ctx context.Context) (models.Publication, error) {
	key, ok := tenancy.Key[int64](ctx)
	if !ok {
		return models.Publication{}, errors.New("the publication profile reads the title of the request's URL")
	}

	return model.Find[models.Publication](ctx, key)
}
