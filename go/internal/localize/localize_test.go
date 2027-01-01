package localize_test

import (
	"testing"

	"halogenhq.dev/halogen/internal/localize"
)

func TestPlaceholdersAreReplacedInOnePass(t *testing.T) {
	got := localize.Replace("Deleted :deleted, skipped :skipped: :unknown at 10:30.", map[string]string{"deleted": "4", "skipped": ":deleted"})
	if want := "Deleted 4, skipped :deleted: :unknown at 10:30."; got != want {
		t.Errorf("the message is %q, not %q", got, want)
	}
	if got := localize.Replace("Page :page of :pages", map[string]string{"page": "1", "pages": "3"}); got != "Page 1 of 3" {
		t.Errorf("the message is %q", got)
	}
}

func TestATagIsALanguageAndItsSubtags(t *testing.T) {
	for _, tag := range []string{"vi", "vi-VN", "en-GB", "pt-BR", "zh-Hant-TW", "de-CH-1996", "fil", "es-419", "th-TH-u-nu-thai", "VI"} {
		if got, err := localize.Tag(tag); err != nil || got != tag {
			t.Errorf("%s is %q, %v", tag, got, err)
		}
	}
	for _, tag := range []string{"", "v", "vi-", "vi_", "-VN", "vi-VN-toolongsubtag", "v1", "vi VN", "en-a", "en-abc", "en-US-US", "en-u", "en-x", "x-private"} {
		if _, err := localize.Tag(tag); err == nil {
			t.Errorf("%q is a tag", tag)
		}
	}
	if got, err := localize.Tag("zh_Hant_TW"); err != nil || got != "zh-Hant-TW" {
		t.Errorf("zh_Hant_TW is %q, %v", got, err)
	}
	if _, err := localize.Tag("en_US_US"); err == nil || err.Error() != `"en_US_US" isn't a BCP 47 language tag, such as "vi" or "vi-VN"` {
		t.Errorf("the error is %v", err)
	}
}

func TestCheckCurrencyTakesThreeLettersInAnyCase(t *testing.T) {
	for given, want := range map[string]string{"VND": "VND", "vnd": "VND", "eUr": "EUR"} {
		if code, err := localize.CheckCurrency(given); err != nil || code != want {
			t.Errorf("CheckCurrency(%q) = %q, %v, not %q", given, code, err, want)
		}
	}
	for _, given := range []string{"", "EU", "EURO", "E1R", "đồng"} {
		if _, err := localize.CheckCurrency(given); err == nil {
			t.Errorf("CheckCurrency(%q) takes it", given)
		}
	}
}
