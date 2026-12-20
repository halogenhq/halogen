package staff

import (
	"strconv"
	"strings"
	"testing"

	"go.laravel.com/db"
	"go.laravel.com/hash"
	"go.laravel.com/mailtest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/admin"
	"demo/models"
	"demo/tests"
)

func TestAPasswordIsTypedTwiceMaskedAndHashed(t *testing.T) {
	client := tests.New(t)
	admin := tests.As(t, client, models.RoleAdmin).WithoutRedirects()
	author := tests.Staff(t, client.Context(), models.RoleAuthor)
	record := staffURL(author)
	stored := func() string { return client.Find[models.User](author.ID).Password }
	before := stored()

	page := halogentest.ReadFormPage(t, admin.Get(record+"/edit").
		AssertPropMissing("record.password").
		AssertPropMissing("record.password_confirmation"))
	password, confirmation := page.Field("password"), page.Field("password_confirmation")
	if password["type"] != "password" || password["revealable"] != true || password["minLength"] != float64(8) {
		t.Errorf("the password's field is %v", password)
	}
	if confirmation["type"] != "password" || confirmation["label"] != "Confirm password" {
		t.Errorf("the confirmation's field is %v", confirmation)
	}

	// The section saves the two fields alone.
	save := func(password, confirmation string) map[string]any {
		return map[string]any{"password": password, "password_confirmation": confirmation}
	}
	section := record + "?_section=1"
	admin.From(record+"/edit").PatchJSON(section, save("", "")).AssertFound()
	if stored() != before {
		t.Error("a blank password replaced the stored hash")
	}
	// The last is longer than bcrypt hashes.
	for _, typed := range [][2]string{{"short", "short"}, {"correct horse", "correct hoarse"}, {strings.Repeat("a", 73), strings.Repeat("a", 73)}} {
		admin.PatchJSON(section, save(typed[0], typed[1])).AssertUnprocessable().AssertInvalid("password")
	}
	admin.WithPrecognition().
		PatchJSON(section, save("correct horse", "correct hoarse")).AssertUnprocessable().AssertInvalid("password")

	admin.PatchJSON(section, save("correct horse", "correct horse")).AssertFound()
	if got := stored(); got == "correct horse" || !hash.Check("correct horse", got) {
		t.Errorf("the stored password is %q", got)
	}
}

func TestAColleagueAddedToTheStaffIsInvited(t *testing.T) {
	client := tests.New(t)
	emails := mailtest.New(client)
	browser := tests.As(t, client, models.RoleAdmin)

	halogentest.ReadFormPage(t, browser.Get("/admin/forge/staff/create")).AssertFormFieldHidden("password")
	// Whatever password the request sends is nobody's: the invitee sets their own.
	browser.From("/admin/forge/staff/create").WithoutRedirects().PostJSON("/admin/forge/staff", map[string]any{
		"name": "Zed", "email": "zed@example.com", "role": models.RoleAuthor,
		"password": "secret123", "password_confirmation": "secret123",
	}).AssertFound()
	zed, err := model.Query[models.User]().WhereEq("email", "zed@example.com").With("publications").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	if zed.Role != models.RoleAuthor || zed.EmailVerifiedAt != nil || hash.Check("secret123", zed.Password) {
		t.Errorf("the colleague is %+v", zed)
	}
	if len(zed.Publications) != 1 || zed.Publications[0].Slug != "forge" {
		t.Errorf("the colleague joins %v", zed.Publications)
	}
	sent := emails.Queued[admin.Invitation]()
	if len(sent) != 1 || !sent[0].HasTo("zed@example.com") {
		t.Errorf("the colleague got %d invitations", len(sent))
	}
}

func TestAFailedInvitationLeavesNoAccount(t *testing.T) {
	client := tests.New(t)
	emails := mailtest.New(client)
	admin := tests.As(t, client, models.RoleAdmin)
	const form = "/admin/forge/staff/create"

	// Mail rejects the two-line recipient name after the invitation inserts the account.
	admin.From(form).WithoutRedirects().PostJSON("/admin/forge/staff", map[string]any{
		"name": "Hoa\nNguyen", "email": "hoa@example.com", "role": models.RoleAuthor,
	}).AssertRedirect(form)
	halogentest.AssertNotified(t, admin.Get(form).AssertOK(), schema.StatusDanger, "Something went wrong, so nothing was saved. Try again.")
	client.AssertDatabaseMissing("users", db.Values{"email": "hoa@example.com"})
	emails.AssertNothingSent()
}

func TestTheTimeZoneIsFoundAmongEveryZoneAsTheAdminTypes(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	admin := tests.As(t, client, models.RoleAdmin)
	dung := tests.Staff(t, ctx, models.RoleViewer)

	found := admin.GetJSON("/admin/forge/staff/fields/timezone/options?search=sao+pa").AssertOK().JSON[[]map[string]any]()
	if len(found) != 1 || found[0]["value"] != "America/Sao_Paulo" || found[0]["label"] != "America/Sao Paulo" {
		t.Errorf("searching the zones for sao pa finds %v", found)
	}

	// The edit page names the zone that the member keeps before any search.
	if err := model.Update(ctx, dung, db.Values{"timezone": "America/Sao_Paulo"}); err != nil {
		t.Fatal(err)
	}
	admin.Get("/admin/forge/staff/"+strconv.FormatInt(dung.ID, 10)+"/edit").AssertOK().
		AssertProp("optionLabels.timezone", "America/Sao Paulo")
}
