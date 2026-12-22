package i18n_test

import (
	"context"
	"strconv"
	"strings"
	"testing"
	"time"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/langtest"
	"halogenhq.dev/halogen/internal/localize"
)

func TestOutsideARequestTheLocaleIsEnglishAndTheZoneUTC(t *testing.T) {
	ctx := context.Background()
	if i18n.Locale(ctx) != "en" || i18n.FormattingLocale(ctx) != "en" || i18n.Timezone(ctx) != time.UTC {
		t.Errorf("the context is in %s, %s and %s", i18n.Locale(ctx), i18n.FormattingLocale(ctx), i18n.Timezone(ctx))
	}
}

func TestAContextKeepsItsLocaleZoneAndFormattingLocale(t *testing.T) {
	zone, err := i18n.LoadZone("Asia/Ho_Chi_Minh")
	if err != nil {
		t.Fatal(err)
	}
	ctx := localize.WithTimezone(langtest.Words{}.In(t, "vi"), zone)
	if i18n.Locale(ctx) != "vi" || i18n.FormattingLocale(ctx) != "vi" || i18n.Timezone(ctx).String() != "Asia/Ho_Chi_Minh" {
		t.Errorf("the context is in %s, %s and %s", i18n.Locale(ctx), i18n.FormattingLocale(ctx), i18n.Timezone(ctx))
	}
	if got := i18n.FormattingLocale(localize.WithFormattingLocale(ctx, "en-GB")); got != "en-GB" {
		t.Errorf("the formatting locale is %s", got)
	}
}

func TestAZoneIsOneOfTheIANADatabase(t *testing.T) {
	if _, err := i18n.LoadZone("Asia/Ho_Chi_Minh"); err != nil {
		t.Error(err)
	}
	for _, name := range []string{"Mars/Olympus", "", "Local"} {
		_, err := i18n.LoadZone(name)
		if err == nil || !strings.HasPrefix(err.Error(), strconv.Quote(name)+` isn't a time zone of the IANA database, such as "Asia/Ho_Chi_Minh": `) {
			t.Errorf("%q: the error is %v", name, err)
		}
	}
}
