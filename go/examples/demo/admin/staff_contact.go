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
	return panels.NewRecordPage[Contact, models.User](newsroom.Words.Label("staff.contact_details")).
		NavigationIcon(schema.IconMail).
		Form(func(c *Contact) *form.Form {
			return form.New(
				form.NewTextInput(&c.Email).Email().Required().MaxLength(255).
					UniqueIn(func(u *models.User) *string { return &u.Email }).
					ValidationMessage(form.RuleKindUnique, newsroom.Words.Label("staff.address_taken")),
				timeZoneSelect(&c.Timezone),
			)
		}).
		MountFunc(func(_ context.Context, _ *models.User, member *models.User) (*Contact, error) {
			return &Contact{Email: member.Email, Timezone: member.Timezone}, nil
		}).
		SubmitFunc(func(ctx context.Context, _ *models.User, member *models.User, contact Contact) (*halogen.Notification, error) {
			return nil, model.Update(ctx, member, db.Values{"email": contact.Email, "timezone": contact.Timezone})
		})
}
