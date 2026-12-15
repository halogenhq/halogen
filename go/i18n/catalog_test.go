package i18n_test

import (
	"context"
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

func TestWordsReadInEnglishAtBootWithTheLabelThatARequestReads(t *testing.T) {
	if words, label := i18n.WordsOf("Newsroom"); words != "Newsroom" || label != nil {
		t.Errorf("WordsOf(Newsroom) = %q, %v, want the words and no label", words, label)
	}
	words, label := i18n.WordsOf(forgeCatalog().Label(forgeCalendar))
	if words != "Calendar" || label == nil {
		t.Fatalf("WordsOf = %q, %v, want en's message and its label", words, label)
	}
	if got := label.Message(i18n.WithLocale(context.Background(), "vi")); got != "Lịch" {
		t.Errorf("the label reads %q in vi", got)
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

func TestACatalogHasEveryKeyInEveryLocaleOfThePanel(t *testing.T) {
	if problems := forgeCatalog().Problems([]string{"en", "vi"}); len(problems) > 0 {
		t.Errorf("the catalog has problems: %v", problems)
	}
	catalog := i18n.NewCatalog("forge", forgeCalendar, forgeStartsAt).
		Messages("en", []byte(`{"calendar": "Calendar", "starts_at": "Starts"}`)).
		Messages("vi", []byte(`{"calendar": "Lịch", "startsat": "Bắt đầu"}`)).
		Messages("de", []byte(`[]`))
	var got []string
	for _, problem := range catalog.Problems([]string{"en", "vi", "pt-BR"}) {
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
