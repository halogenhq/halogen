package staff

import (
	"testing"

	"demo/models"
	"demo/tests"
)

func TestAnAdminReadsTheWritersAccess(t *testing.T) {
	client := tests.New(t)
	path := staffURL(member(t, client, models.RoleAuthor)) + "/access"
	page := as(client, member(t, client, models.RoleAdmin)).Get(path).AssertOK()
	answers := page.Prop[map[string]string]("record.abilities")
	for name, want := range map[string]string{
		"posts · PostPolicy::create":                    "Allowed",
		"staff · UserPolicy::create":                    "Denied",
		"posts · PostPolicy::update":                    "Depends on the record",
		"comments · CommentPolicy::restore":             "Depends on the record",
		"comments · CommentPolicy::force_delete":        "Depends on the record",
		"calendar · CalendarPage::authorize":            "Allowed",
		"website/settings · AdminPolicy::view_settings": "Allowed",
	} {
		if answers[name] != want {
			t.Errorf("%s = %q, want %q", name, answers[name], want)
		}
	}
	as(client, member(t, client, models.RoleModerator)).Get(path).AssertForbidden()
}
