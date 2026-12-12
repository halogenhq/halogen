package admin

import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"demo/models"
	"demo/policies"
)

// Settings is what the Settings page edits of the publication's settings.
type Settings struct {
	SiteName                 string  `json:"site_name"`
	Tagline                  *string `json:"tagline"`
	ContactEmail             string  `json:"contact_email"`
	CommentsEnabledByDefault bool    `json:"comments_enabled_by_default"`
	StructuredData           *string `json:"structured_data"`
}

// SettingsPage is the publication's settings: a singular record, which the
// page reads in its mount and writes in its submit. The staff who read the
// settings open it, and only the editors save it.
func SettingsPage() *halogen.Page[Settings, models.User] {
	return halogen.NewPage[Settings, models.User]("Settings", policies.ViewSettings).
		NavigationIcon("settings").
		NavigationGroup(deskAdministration).
		Form(func(s *Settings) *form.Form {
			return form.New(
				// A settings page reads down its headings, each beside the
				// fields it describes.
				form.NewSection("Publication").
					Description("The magazine's name, and where readers write to.").
					Aside().
					InlineLabel().
					Schema(
						form.NewTextInput(&s.SiteName).Required().MaxLength(100),
						form.NewTextInput(&s.Tagline).MaxLength(255),
						form.NewTextInput(&s.ContactEmail).
							Email().
							Required().
							HelperText("Where readers write to, and the sender of the magazine's mail."),
						form.NewToggle(&s.CommentsEnabledByDefault).Label("Open new posts for comments"),
					),
				form.NewSection("Search engines").
					Description("The publisher's JSON-LD, which the website embeds in every page.").
					Aside().
					Schema(form.NewCodeEditor(&s.StructuredData).Label("Structured data").Language(schema.LanguageJSON)),
			)
		}).
		MountFunc(func(ctx context.Context, _ *models.User) (*Settings, error) {
			setting, err := currentSetting(ctx)
			if err != nil {
				return nil, err
			}

			return &Settings{
				SiteName:                 setting.SiteName,
				Tagline:                  setting.Tagline,
				ContactEmail:             setting.ContactEmail,
				CommentsEnabledByDefault: setting.CommentsEnabledByDefault == nil || *setting.CommentsEnabledByDefault,
				StructuredData:           setting.StructuredData,
			}, nil
		}).
		SubmitFor(policies.UpdateSettings).
		SubmitFunc(func(ctx context.Context, _ *models.User, settings Settings) (*halogen.Notification, error) {
			setting, err := currentSetting(ctx)
			if err != nil {
				return nil, err
			}

			return nil, model.Update(ctx, setting, db.Values{
				"site_name":                   settings.SiteName,
				"tagline":                     settings.Tagline,
				"contact_email":               settings.ContactEmail,
				"comments_enabled_by_default": settings.CommentsEnabledByDefault,
				"structured_data":             settings.StructuredData,
			})
		})
}

// currentSetting returns the publication's settings, the seed's one row.
func currentSetting(ctx context.Context) (*models.Setting, error) {
	setting, err := model.Query[models.Setting]().OrderBy("id").First(ctx)
	if err != nil {
		return nil, err
	}

	return &setting, nil
}
