package i18n_test

import (
	"context"
	"fmt"
	"strings"
	"testing"

	"halogenhq.dev/halogen/i18n"
)

type forge string

const (
	forgeCalendar forge = "calendar"
	forgeStartsAt forge = "starts_at"
	forgeWeek     forge = "meetups.this_week"
)

func forgeCatalog() *i18n.Catalog[forge] {
	return i18n.NewCatalog("forge", forgeCalendar, forgeStartsAt, forgeWeek).
		Messages("en", []byte(`{"calendar": "Calendar", "starts_at": "Starts", "meetups.this_week": ":count meetups this week"}`)).
		Messages("vi", []byte(`{"calendar": "Lịch", "starts_at": "Bắt đầu", "meetups.this_week": ":count buổi gặp tuần này"}`))
}

func TestAnApplicationsKeyReadsInTheRequestsLocale(t *testing.T) {
	catalog := forgeCatalog()
	vi := i18n.WithLocale(context.Background(), "vi")
	if got := catalog.Message(vi, forgeCalendar); got != "Lịch" {
		t.Errorf("vi's calendar is %q", got)
	}
	if got := catalog.Message(context.Background(), forgeCalendar); got != "Calendar" {
		t.Errorf("en's calendar is %q", got)
	}
	if got := catalog.Message(i18n.WithLocale(context.Background(), "fr"), forgeStartsAt); got != "Starts" {
		t.Errorf("a locale that the catalog lacks reads %q", got)
	}
	if got := catalog.MessageWith(vi, forgeWeek, map[string]string{"count": "3"}); got != "3 buổi gặp tuần này" {
		t.Errorf("the message is %q", got)
	}
	if got := catalog.Message(vi, forge("nowhere")); got != "nowhere" {
		t.Errorf("an undeclared key reads %q", got)
	}
}

func TestACountedMessageTakesTheFormOfItsCount(t *testing.T) {
	const held forge = "meetups.held"
	catalog := i18n.NewCatalog("forge", held).
		Messages("en", []byte(`{"meetups.held.one": ":count meetup at :venue", "meetups.held.other": ":count meetups at :venue"}`)).
		Messages("vi", []byte(`{"meetups.held.other": ":count buổi gặp tại :venue"}`))
	if problems := catalog.Problems([]string{"en", "vi"}, nil); len(problems) > 0 {
		t.Fatalf("a counted message's forms are its key's: %v", problems)
	}
	hub := map[string]string{"venue": "Hub"}
	en, vi, fr := context.Background(), i18n.WithLocale(context.Background(), "vi"), i18n.WithLocale(context.Background(), "fr")
	for _, c := range []struct {
		ctx   context.Context
		count int
		want  string
	}{
		{en, 1, "1 meetup at Hub"},
		{en, 12, "12 meetups at Hub"},
		{vi, 1, "1 buổi gặp tại Hub"},
		{fr, 1, "1 meetup at Hub"},
	} {
		if got := catalog.MessageCount(c.ctx, held, c.count, hub); got != c.want {
			t.Errorf("%d reads %q, not %q", c.count, got, c.want)
		}
	}
	if problems := i18n.NewCatalog("forge", held).Messages("en", []byte(`{"meetups.held.one": "one"}`)).Problems([]string{"en"}, nil); len(problems) != 1 || !strings.Contains(problems[0].Error(), `lack "meetups.held"`) {
		t.Errorf("a counted message without its other form: %v", problems)
	}
}

func TestALabelIsNamedByItsKeyInEveryLocale(t *testing.T) {
	label := forgeCatalog().Label(forgeCalendar)
	if got := label.Key(); got != "calendar" {
		t.Errorf("a catalog's label is named %q", got)
	}
	if got := i18n.LabelOf(label).Message(i18n.WithLocale(context.Background(), "vi")); got != "Lịch" {
		t.Errorf("LabelOf keeps a catalog's label, which reads %q", got)
	}
	words := i18n.LabelOf("Newsroom")
	if words.Key() != "Newsroom" || words.Message(i18n.WithLocale(context.Background(), "vi")) != "Newsroom" {
		t.Errorf("words are their own key and message: %q, %q", words.Key(), words.Message(context.Background()))
	}
}

func TestLabelsAreEqualByTheirWordsOrTheirCatalogsKey(t *testing.T) {
	catalog := forgeCatalog()
	calendar := catalog.Label(forgeCalendar)
	if !calendar.Equal(catalog.Label(forgeCalendar)) || !i18n.LabelOf("Newsroom").Equal(i18n.LabelOf("Newsroom")) {
		t.Error("a label isn't equal to itself")
	}
	for name, other := range map[string]i18n.Label{
		"another key":                      catalog.Label(forgeStartsAt),
		"the same key of another catalog":  forgeCatalog().Label(forgeCalendar),
		"words that spell the key":         i18n.LabelOf("calendar"),
		"words that spell the key's label": i18n.LabelOf("Calendar"),
	} {
		if calendar.Equal(other) || other.Equal(calendar) {
			t.Errorf("a catalog's label is equal to %s", name)
		}
	}
}

func TestAHostsTranslationsGiveTheCatalogALocaleAndTheirKeysAreItsOwn(t *testing.T) {
	catalog := i18n.NewCatalog("forge", forgeCalendar, forgeStartsAt).
		Messages("en", []byte(`{"calendar": "Calendar", "starts_at": "Starts"}`))
	vi := map[string]map[string]string{"vi": {"calendar": "Lịch", "starts_at": "Bắt đầu"}}
	if problems := catalog.Problems([]string{"en", "vi"}, vi); len(problems) > 0 {
		t.Errorf("the host's translations give vi: %v", problems)
	}
	misspelt := map[string]map[string]string{"vi": {"calendar": "Lịch", "startsat": "Bắt đầu"}}
	got := fmt.Sprint(catalog.Problems([]string{"en", "vi"}, misspelt))
	for _, want := range []string{`the forge catalog's vi messages lack "starts_at"`, `the panel's vi translations of the forge catalog name keys that it doesn't declare: "startsat"`} {
		if !strings.Contains(got, want) {
			t.Errorf("the problems don't say %s: %s", want, got)
		}
	}
}

func TestACatalogHasEveryKeyInEveryLocaleOfThePanel(t *testing.T) {
	if problems := forgeCatalog().Problems([]string{"en", "vi"}, nil); len(problems) > 0 {
		t.Errorf("the catalog has problems: %v", problems)
	}
	catalog := i18n.NewCatalog("forge", forgeCalendar, forgeStartsAt).
		Messages("en", []byte(`{"calendar": "Calendar", "starts_at": "Starts"}`)).
		Messages("vi", []byte(`{"calendar": "Lịch", "startsat": "Bắt đầu"}`)).
		Messages("de", []byte(`[]`))
	var got []string
	for _, problem := range catalog.Problems([]string{"en", "vi", "pt-BR"}, nil) {
		got = append(got, problem.Error())
	}
	for _, want := range []string{
		`the forge catalog's de messages aren't a JSON object of messages: `,
		`the forge catalog's vi messages lack "starts_at"`,
		`the forge catalog has no pt-BR messages, a locale of the panel: add them with Messages("pt-BR", ...)`,
		`the forge catalog's vi messages name keys that it doesn't declare: "startsat"`,
	} {
		if !strings.Contains(strings.Join(got, "\n"), want) {
			t.Errorf("the problems don't say %s:\n%s", want, strings.Join(got, "\n"))
		}
	}
}

func TestALocaleThatTheCatalogHoldsCoversItsKeysThoughThePanelDoesntShowIt(t *testing.T) {
	catalog := i18n.NewCatalog("forge", forgeCalendar, forgeStartsAt).
		Messages("en", []byte(`{"calendar": "Calendar", "starts_at": "Starts"}`)).
		Messages("vi", []byte(`{"calendar": "Lịch"}`))
	got := fmt.Sprint(catalog.Problems([]string{"en"}, nil))
	if want := `the forge catalog's vi messages lack "starts_at"`; !strings.Contains(got, want) {
		t.Errorf("the problems don't say %s: %s", want, got)
	}
}
