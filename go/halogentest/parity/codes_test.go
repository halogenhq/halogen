package parity

import (
	"maps"
	"testing"

	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest/conformance"
	"halogenhq.dev/halogen/table"
)

func init() {
	maps.Copy(declarations, conformance.Declarations{"v1/codes.json": standardCodes})
}

func standardCodes(t testing.TB) []conformance.Parts {
	return []conformance.Parts{
		{Form: new(formOf(t, func(p *story) *form.Form {
			return form.New(
				form.NewCountrySelect(&p.Category).Label("Country").Only("SG", "TH", "VN").Preferred("VN"),
				form.NewTimeZoneSelect(&p.Slug).Label("Time zone").Only("Asia/Ho_Chi_Minh", "UTC"),
				form.NewCurrencySelect(&p.Status).Label("Currency").Only("VND", "USD"),
				form.NewLanguageSelect(&p.Tags).Label("Languages").Multiple().Only("en", "vi"),
			)
		}))},
		{Resource: new(listOf(t, func(p *post) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Title),
				table.NewTextColumn(&p.Category).Label("Country").CountryName(),
				table.NewTextColumn(&p.Slug).Label("Time zone").TimeZoneName(),
				table.NewTextColumn(&p.Status).Label("Currency").CurrencyName(),
				table.NewTextColumn(&p.Tags).Label("Languages").LanguageName(),
			)
		}))},
		{Infolist: new(infolistOf(t, func(p *article) *entries.Infolist {
			return entries.New(
				entries.NewTextEntry(&p.Keywords).Label("Country").CountryName(),
				entries.NewTextEntry(&p.Slug).Label("Time zone").TimeZoneName(),
				entries.NewTextEntry(&p.Status).Label("Currency").CurrencyName(),
				entries.NewTextEntry(&p.Tags).Label("Languages").LanguageName(),
			)
		}))},
	}
}
