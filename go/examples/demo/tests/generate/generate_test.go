// Package generate runs Halogen's generators on The Forge's own models
// and tables.
package generate

import (
	"fmt"
	"os"
	"path/filepath"
	"strings"
	"testing"

	"go.laravel.com/db"
	"go.laravel.com/laraveltest"

	"demo/tests"
)

func read(t *testing.T, base, path string) string {
	t.Helper()
	data, err := os.ReadFile(filepath.Join(base, path))
	if err != nil {
		t.Fatal(err)
	}

	return string(data)
}

func assertHolds(t *testing.T, source string, wants ...string) {
	t.Helper()
	for _, want := range wants {
		if !strings.Contains(source, want) {
			t.Errorf("the file doesn't hold %s:\n%s", want, source)
		}
	}
}

// In a package of its own, as a server database seeds once a package.
func TestGenerateReadsTheMagazinesOwnModelsAndTables(t *testing.T) {
	base := t.TempDir()
	if err := os.WriteFile(filepath.Join(base, "go.mod"), []byte("module demo\n\ngo 1.27\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	if err := os.CopyFS(filepath.Join(base, "models"), os.DirFS("../../models")); err != nil {
		t.Fatal(err)
	}
	public, err := filepath.Abs("../../public")
	if err != nil {
		t.Fatal(err)
	}
	// The panels refuse to boot without their theme and their asset module.
	if err := os.Symlink(public, filepath.Join(base, "public")); err != nil {
		t.Fatal(err)
	}
	client := tests.New(t, laraveltest.Env(map[string]string{"APP_BASE_PATH": base}))
	// SQLite's varchar keeps no length.
	maxLength := func(length int) string {
		if db.From(client.Context()).Dialect() == db.SQLite {
			return ""
		}

		return fmt.Sprintf(".MaxLength(%d)", length)
	}

	client.Command("make:halogen-resource Venue").AssertSuccessful()
	assertHolds(t, read(t, base, "admin/venues.go"),
		"form.NewTextInput(&p.Name)"+maxLength(255)+".Required(),",
		"form.NewTextInput(&p.CountryCode)"+maxLength(2)+".Required(),",
		"form.NewCheckboxList(&p.Amenities).EnumOptions(",
		"form.NewKeyValue(&p.Details),",
		"table.NewTextColumn(&p.Capacity).Numeric(0).Sortable(),",
	)

	client.Command("make:halogen-resource AgendaItem").AssertSuccessful().
		AssertErrorOutputContains("The panel has no resource of Meetup, so the form takes meetup_id as it is typed. Run `laravel make:halogen-resource Meetup`")
	client.Command("make:halogen-resource Meetup").AssertSuccessful().
		AssertErrorOutputContains("The panel has no resource of Issue, so the resource has no manager of Issues.").
		AssertErrorOutputContains("The speakers column of Meetup is left out: the generator writes no field for a list of Speaker, so add one by hand, such as a Repeater of its fields.")
	meetups := read(t, base, "admin/meetups.go")
	assertHolds(t, meetups,
		`form.NewSelect(&p.VenueID).Relationship(&p.Venue, &p.Venue.Name).Searchable(),`,
		"form.NewSelect(&p.Kind).EnumOptions(models.MeetupKindTalk, models.MeetupKindWorkshop, models.MeetupKindSocial),",
		"form.NewCheckboxList(&p.Audiences).EnumOptions(",
		"form.NewTagsInput(&p.Languages),",
		"form.NewRichEditor(&p.Description),",
		"form.NewKeyValue(&p.SlideNames),",
		"form.NewTextarea(&p.CancellationReason),",
		"EnumLabels(models.MeetupKindTalk, models.MeetupKindWorkshop, models.MeetupKindSocial)",
		`table.NewRelationshipSelectFilter(&p.Venue, &p.Venue.Name).Searchable(),`,
		"table.NewSelectFilter(&p.Kind).EnumOptions(",
		"table.NewTernaryFilter(&p.Online),",
	)
	if strings.Contains(meetups, "table.NewTextColumn(&p.CancellationReason)") {
		t.Errorf("the list shows long text:\n%s", meetups)
	}
	// The agenda's manager reads its own table, whose time of day is text in Go.
	assertHolds(t, read(t, base, "admin/meetup_agenda_items.go"),
		"form.NewTextInput(&r.Title)"+maxLength(255)+".Required(),",
		"form.NewTimePicker(&r.StartsAt).Required(),",
	)
}
