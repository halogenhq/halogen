package admin

import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/validation/rule"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"demo/models"
)

// Contact is how the newsroom reaches a staff member.
type Contact struct {
	Email string `json:"email"`
	// Timezone is the zone they work in, or none for the newsroom's own,
	// Hanoi's.
	Timezone *string `json:"timezone"`
}

// ContactDetails is a staff member's contact details, a second edit page
// beside their profile: the editors keep a colleague's address and working
// hours current without the profile's role, password and beats. A colleague
// who may view the record reads them, and the staff policy's Update decides
// who changes them.
func ContactDetails() *halogen.RecordPage[Contact, models.User, models.User] {
	return halogen.NewRecordPage[Contact, models.User, models.User]("Contact details").
		NavigationIcon(schema.IconMail).
		Form(func(c *Contact) *form.Form {
			return form.New(
				form.NewTextInput(&c.Email).Email().Required().MaxLength(255).
					UniqueIn(func(u *models.User) *string { return &u.Email }).
					ValidationMessage(form.RuleKindUnique, "A colleague already has this address."),
				form.NewTextInput(&c.Timezone).
					Label("Time zone").
					Rules(rule.Timezone).
					Placeholder("Asia/Ho_Chi_Minh, the newsroom's").
					HelperText("The panel shows them times in this zone."),
			)
		}).
		MountFunc(func(_ context.Context, _ *models.User, member *models.User) (*Contact, error) {
			return &Contact{Email: member.Email, Timezone: member.Timezone}, nil
		}).
		SubmitFunc(func(ctx context.Context, _ *models.User, member *models.User, contact Contact) (*halogen.Notification, error) {
			return nil, model.Update(ctx, member, db.Values{"email": contact.Email, "timezone": contact.Timezone})
		})
}
