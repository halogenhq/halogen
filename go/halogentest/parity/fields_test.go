package parity

import (
	"context"
	"encoding/json/jsontext"
	"maps"
	"testing"
	"time"

	"go.laravel.com/date"
	"go.laravel.com/db"

	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest/conformance"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

func init() {
	maps.Copy(declarations, conformance.Declarations{
		"v1/select.json":                     selectField,
		"v1/select-choices.json":             selectChoices,
		"v1/choice-defaults.json":            choiceDefaults,
		"v1/zero-limits.json":                zeroLimits,
		"v1/repeated-setters.json":           repeatedSetters,
		"v1/select-search-results.json":      selectSearchResults,
		"v1/morph-to-select.json":            morphToSelect,
		"v1/tree-select.json":                treeSelect,
		"v1/checkbox-list.json":              checkboxList,
		"v1/choice-parents.json":             choiceParents,
		"v1/radio.json":                      radio,
		"v1/toggle-buttons.json":             toggleButtons,
		"v1/tags-input.json":                 tagsInput,
		"v1/key-value.json":                  keyValue,
		"v1/color-picker.json":               colorPicker,
		"v1/icon-picker.json":                iconPicker,
		"v1/phone-input.json":                phoneInput,
		"v1/text-details.json":               textDetails,
		"v1/money-input.json":                moneyInput,
		"v1/choice-details.json":             choiceDetails,
		"v1/time-picker.json":                timePicker,
		"v1/time-picker-steps.json":          timePickerSteps,
		"v1/date-time-picker-calendar.json":  dateTimePickerCalendar,
		"v1/date-time-picker-wall-time.json": dateTimePickerWallTime,
		"v1/date-range-picker.json":          dateRangePicker,
		"v1/slider.json":                     slider,
		"v1/code-editor.json":                codeEditor,
	})
}

type story struct {
	ID            int64                      `json:"id"`
	Title         string                     `json:"title"`
	Slug          string                     `json:"slug"`
	Excerpt       *string                    `json:"excerpt"`
	Status        string                     `json:"status"`
	Sponsored     bool                       `json:"sponsored"`
	PublishedAt   *time.Time                 `json:"published_at"`
	CreatedAt     time.Time                  `json:"created_at"`
	EmbargoOn     *date.Date                 `json:"embargo_on"`
	ReadingTime   *int32                     `json:"reading_time"`
	Fee           *float64                   `json:"fee"`
	FeeRange      *db.JSON[[2]float64]       `json:"fee_range"`
	Tags          db.JSON[[]string]          `json:"tags"`
	Channels      db.JSON[[]string]          `json:"channels"`
	Sources       db.JSON[map[string]string] `json:"sources"`
	Links         db.JSON[[][2]string]       `json:"links"`
	Keywords      *string                    `json:"keywords"`
	Category      *string                    `json:"category"`
	AccentColor   *string                    `json:"accent_color"`
	Icon          *string                    `json:"icon"`
	Content       *string                    `json:"content"`
	NewsletterAt  *string                    `json:"newsletter_at"`
	LaunchPartyAt *time.Time                 `json:"launch_party_at"`
	SchemaMarkup  *db.JSON[jsontext.Value]   `json:"schema_markup"`
	AuthorID      int64                      `json:"author_id"`
	Author        *staff                     `json:"author,omitzero" model:"belongs_to"`
}

type coauthored struct {
	ID     int64   `json:"id"`
	Author []staff `json:"author,omitzero" model:"belongs_to_many"`
}

type meetup struct {
	ID       int64     `json:"id"`
	Title    string    `json:"title"`
	StartsAt time.Time `json:"starts_at"`
	EndsAt   time.Time `json:"ends_at"`
}

func selectField(t testing.TB) []conformance.Parts {
	return []conformance.Parts{
		{Form: new(formOf(t, func(p *story) *form.Form {
			return form.New(form.NewSelect(&p.Status).
				Options(form.Option("draft", "Draft"), form.Option("review", "In review"), form.Option("published", "Published")).
				Default("draft").
				Required())
		}))},
		{Form: new(formOf(t, func(p *story) *form.Form {
			return form.New(form.NewSelect(&p.Tags).
				Options(form.Option("rust", "Rust"), form.Option("ops", "Operations"), form.Option("web", "Web")).
				Multiple().
				Searchable().
				MinItems(1).
				MaxItems(3))
		}))},
		{Form: new(formOf(t, func(p *story) *form.Form {
			return form.New(form.NewSelect(&p.Sponsored).Boolean())
		}))},
		{Form: new(shownFormOf(t, func(p *story) *form.Form {
			return form.New(form.NewSelect(&p.Category).
				OptionGroups(
					form.NewOptionGroup("Engineering", form.Option("rust", "Rust"), form.Option("web", "Web")),
					form.NewOptionGroup("Community", form.Option("events", "Events"), form.Option("jobs", "Jobs")),
				).
				DisabledOptionsFunc(func(_ context.Context, category string) bool { return category == "jobs" }))
		}))},
		{Form: new(formOf(t, func(p *story) *form.Form {
			return form.New(form.NewSelect(&p.AuthorID).Relationship(&p.Author, &p.Author.Name).Label("Author").Searchable().Preload())
		}))},
		{Form: new(formOf(t, func(p *coauthored) *form.Form {
			return form.New(form.NewBelongsToManySelect(&p.Author, func(s *staff) *string { return &s.Name }).Label("Authors").Searchable())
		}))},
		{Form: new(formOf(t, func(p *story) *form.Form {
			return form.New(
				form.NewSelect(&p.Status).Options(form.Option("draft", "Draft"), form.Option("published", "Published")),
				form.NewSelect(&p.Category).OptionsFunc(func(context.Context, []string) ([]schema.SelectOption, error) {
					return []schema.SelectOption{{Value: "rust", Label: "Rust"}}, nil
				}, &p.Status),
			)
		}))},
	}
}

type leadable interface{ leadable() }

func (*article) leadable() {}
func (*meetup) leadable()  {}

type newsletter struct {
	ID       int64   `json:"id"`
	LeadType *string `json:"lead_type"`
	LeadID   *int64  `json:"lead_id"`

	Lead leadable `json:"lead,omitzero" model:"morph_to"`
}

type banner struct {
	ID         int64  `json:"id"`
	TargetType string `json:"target_type"`
	TargetID   int64  `json:"target_id"`

	Target leadable `json:"target,omitzero" model:"morph_to"`
}

func morphToSelect(t testing.TB) []conformance.Parts {
	return []conformance.Parts{
		{Form: new(formOf(t, func(n *newsletter) *form.Form {
			return form.New(form.NewMorphToSelect(&n.Lead,
				form.NewMorphToSelectType(func(a *article) *string { return &a.Title }),
				form.NewMorphToSelectType(func(m *meetup) *string { return &m.Title }).Label("Event"),
			))
		}))},
		{Form: new(formOf(t, func(b *banner) *form.Form {
			return form.New(form.NewMorphToSelect(&b.Target, form.NewMorphToSelectType(func(a *article) *string { return &a.Title })).
				Label("Opens").
				Placeholder("Search the archive").
				Hint("Articles alone").
				HelperText(form.Markdown("Readers land on [the archive](https://theforge.test/archive) from the banner.")))
		}))},
	}
}

func selectSearchResults(t testing.TB) []conformance.Parts {
	return []conformance.Parts{
		{Form: new(formOf(t, func(p *story) *form.Form {
			return form.New(form.NewSelect(&p.Category).
				SearchResultsFunc(func(_ context.Context, search string) ([]schema.SelectOption, error) {
					return []schema.SelectOption{{Value: search, Label: search}}, nil
				}).
				OptionLabelsFunc(func(_ context.Context, values []string) ([]schema.SelectOption, error) {
					var labelled []schema.SelectOption
					for _, value := range values {
						labelled = append(labelled, schema.SelectOption{Value: value, Label: value})
					}
					return labelled, nil
				}))
		}))},
	}
}

func selectChoices(t testing.TB) []conformance.Parts {
	return []conformance.Parts{
		{Form: new(formOf(t, func(p *story) *form.Form {
			return form.New(form.NewSelect(&p.Status).
				Options(form.Option("draft", "Draft"), form.Option("published", "Published")).
				Descriptions(map[string]string{"draft": "Only the staff can read it."}).
				Icons(map[string]schema.Icon{"published": "globe"}).
				Searchable().
				EmptyMessage("No such status.").
				Position(schema.SelectPositionTop).
				Prefix("Now").
				SuffixIcon("info"))
		}))},
		{Form: new(formOf(t, func(p *story) *form.Form {
			return form.New(form.NewSelect(&p.Tags).
				Options(form.Option("rust", "Rust"), form.Option("ops", "Operations")).
				Multiple().
				Reorderable())
		}))},
		{Form: new(formOf(t, func(p *story) *form.Form {
			return form.New(form.NewSelect(&p.AuthorID).
				Relationship(&p.Author, &p.Author.Name).
				Label("Author").
				OptionImageFunc(func(*staff) string { return "/storage/avatars/ada.png" }).
				SearchDebounce(500 * time.Millisecond))
		}))},
	}
}

func choiceDefaults(t testing.TB) []conformance.Parts {
	return []conformance.Parts{
		{Form: new(formOf(t, func(p *story) *form.Form {
			return form.New(
				form.NewSelect(&p.AuthorID).Label("Author").Options(form.Option("1", "Ada"), form.Option("2", "Grace")).Default(2),
				form.NewRadio(&p.ReadingTime).Options(form.Option("5", "Five minutes"), form.Option("10", "Ten minutes")).Default(5))
		}))},
	}
}

type limited struct {
	ID      int64             `json:"id"`
	Tags    db.JSON[[]string] `json:"tags"`
	Credits db.JSON[[]credit] `json:"credits"`
}

func zeroLimits(t testing.TB) []conformance.Parts {
	return []conformance.Parts{
		{Form: new(formOf(t, func(p *limited) *form.Form {
			return form.New(
				form.NewTagsInput(&p.Tags).MaxItems(0),
				form.NewRepeater(&p.Credits).MaxItems(0).Schema(func(c *credit) []form.Component {
					return []form.Component{form.NewTextInput(&c.Name).Required()}
				}))
		}))},
	}
}

type repeated struct {
	ID        int64             `json:"id"`
	Category  *string           `json:"category"`
	EmbargoOn *date.Date        `json:"embargo_on"`
	Tags      db.JSON[[]string] `json:"tags"`
}

func repeatedSetters(t testing.TB) []conformance.Parts {
	return []conformance.Parts{
		{Form: new(formOf(t, func(p *repeated) *form.Form {
			return form.New(
				form.NewTextInput(&p.Category).MaxLength(40).MaxLength(20).Datalist("Rust").Datalist("Laravel"),
				form.NewDatePicker(&p.EmbargoOn).
					MinDate(date.Date{Year: 2026, Month: 1, Day: 1}).
					MinDate(date.Date{Year: 2025, Month: 1, Day: 1}).
					MaxDate(date.Date{Year: 2026, Month: 12, Day: 31}).
					MaxDate(date.Date{Year: 2027, Month: 6, Day: 30}),
				form.NewTagsInput(&p.Tags).Suggestions("rust").Suggestions("ops").Default("rust"))
		}))},
	}
}

func treeSelect(t testing.TB) []conformance.Parts {
	return []conformance.Parts{
		{Form: new(formOf(t, func(p *story) *form.Form {
			return form.New(form.NewTreeSelect(&p.AuthorID, &p.Author, &p.Author.Name, &p.Author.ID).Label("Mentor").Expanded())
		}))},
	}
}

func checkboxList(t testing.TB) []conformance.Parts {
	return []conformance.Parts{
		{Form: new(formOf(t, func(p *story) *form.Form {
			return form.New(form.NewCheckboxList(&p.Channels).
				Options(form.Option("web", "Website"), form.Option("newsletter", "Newsletter"), form.Option("social", "Social media")).
				Columns(2).
				BulkToggleable())
		}))},
		// The request's user may not choose print.
		{Form: new(shownFormOf(t, func(p *story) *form.Form {
			return form.New(form.NewCheckboxList(&p.Channels).
				Options(form.Option("web", "Website")).
				OptionGroups(
					form.NewOptionGroup("Email", form.Option("newsletter", "Newsletter"), form.Option("digest", "Weekly digest")),
					form.NewOptionGroup("Paper", form.Option("print", "Print")),
				).
				DisabledOptionsFunc(func(_ context.Context, channel string) bool { return channel == "print" }))
		}))},
		{Form: new(formOf(t, func(p *story) *form.Form {
			return form.New(form.NewCheckboxList(&p.Channels).
				Options(form.Option("web", "Website"), form.Option("newsletter", "Newsletter")).
				Descriptions(map[string]string{"newsletter": "Every Friday."}).
				Cards().
				Icons(map[string]schema.Icon{"newsletter": schema.IconMail}))
		}))},
	}
}

func radio(t testing.TB) []conformance.Parts {
	return []conformance.Parts{
		{Form: new(formOf(t, func(p *story) *form.Form {
			return form.New(
				form.NewRadio(&p.Status).
					Options(form.Option("draft", "Draft"), form.Option("published", "Published")).
					Descriptions(map[string]string{"draft": "Only staff see it.", "published": "Everyone sees it."}).
					Default("draft"),
				form.NewRadio(&p.Sponsored).Boolean().Inline(),
			)
		}))},
		{Form: new(formOf(t, func(p *story) *form.Form {
			return form.New(form.NewRadio(&p.Status).
				Options(form.Option("draft", "Draft"), form.Option("published", "Published")).
				Descriptions(map[string]string{"draft": "Only staff see it.", "published": "Everyone sees it."}).
				Cards().
				Icons(map[string]schema.Icon{"draft": schema.IconPencil, "published": schema.IconGlobe}).
				Columns(2).
				Default("draft"))
		}))},
	}
}

func toggleButtons(t testing.TB) []conformance.Parts {
	return []conformance.Parts{
		{Form: new(formOf(t, func(p *story) *form.Form {
			return form.New(form.NewToggleButtons(&p.Status).
				Options(form.Option("draft", "Draft"), form.Option("published", "Published")).
				Colors(map[string]schema.Color{"draft": schema.ColorGray, "published": schema.ColorSuccess}).
				Icons(map[string]schema.Icon{"draft": "pencil", "published": "check"}).
				Grouped().
				Default("draft"))
		}))},
		{Form: new(formOf(t, func(p *story) *form.Form {
			return form.New(
				form.NewToggleButtons(&p.Channels).Options(form.Option("web", "Website"), form.Option("newsletter", "Newsletter")).Multiple(),
				form.NewToggleButtons(&p.Sponsored).Boolean(),
			)
		}))},
	}
}

func tagsInput(t testing.TB) []conformance.Parts {
	return []conformance.Parts{
		{Form: new(formOf(t, func(p *story) *form.Form {
			return form.New(
				form.NewTagsInput(&p.Tags).Suggestions("rust", "ops", "web"),
				form.NewSeparatedTagsInput(&p.Keywords, ","),
			)
		}))},
		{Form: new(formOf(t, func(p *story) *form.Form {
			return form.New(form.NewTagsInput(&p.Tags).Suggestions("rust", "ops", "web").WithoutNewTags().EmptyMessage("No topic matches."))
		}))},
	}
}

func keyValue(t testing.TB) []conformance.Parts {
	return []conformance.Parts{
		{Form: new(formOf(t, func(p *story) *form.Form {
			return form.New(form.NewKeyValue(&p.Sources).
				KeyLabel("Outlet").
				ValueLabel("Link").
				KeyPlaceholder("The Forge").
				ValuePlaceholder("https://"))
		}))},
		{Form: new(formOf(t, func(p *story) *form.Form {
			return form.New(form.NewKeyValue(&p.Links).KeyLabel("Outlet").ValueLabel("Link"))
		}))},
	}
}

func colorPicker(t testing.TB) []conformance.Parts {
	return []conformance.Parts{
		{Form: new(formOf(t, func(p *story) *form.Form {
			return form.New(form.NewColorPicker(&p.AccentColor).Default("#f97316"))
		}))},
	}
}

func iconPicker(t testing.TB) []conformance.Parts {
	picker := formOf(t, func(p *story) *form.Form { return form.New(form.NewIconPicker(&p.Icon)) })

	return []conformance.Parts{
		{Form: new(formOf(t, func(p *story) *form.Form {
			return form.New(form.NewIconPicker(&p.Icon).Default(schema.IconNewspaper))
		}))},
		{Form: &picker},
		{Form: &picker},
	}
}

func phoneInput(t testing.TB) []conformance.Parts {
	phone := func(p *story) *form.PhoneInput {
		return form.NewPhoneInput(&p.Keywords).Label("Phone").DefaultCountry("VN")
	}

	return []conformance.Parts{
		{Form: new(formOf(t, func(p *story) *form.Form {
			return form.New(
				phone(p).Only("VN", "SG", "TH").HelperText("The box office."),
				form.NewPhoneInput(&p.Slug).
					Label("Desk").
					Required().
					Format(schema.PhoneFormatNational).
					Autocomplete(schema.AutocompleteOff).
					Default("+842438260199"),
			)
		}))},
		{Form: new(formOf(t, func(p *story) *form.Form { return form.New(phone(p).Format(schema.PhoneFormatNational)) }))},
		{Form: new(formOf(t, func(p *story) *form.Form { return form.New(phone(p)) }))},
		{Resource: new(listOf(t, func(p *post) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Title),
				table.NewTextColumn(&p.Category).Label("Phone").Phone(schema.PhoneFormatInternational),
				table.NewTextColumn(&p.Slug).Label("Desk").Phone(schema.PhoneFormatNational),
			)
		}))},
		{Infolist: new(infolistOf(t, func(p *article) *entries.Infolist {
			return entries.New(
				entries.NewTextEntry(&p.Keywords).Label("Phone").Phone(schema.PhoneFormatInternational),
				entries.NewTextEntry(&p.Slug).Label("Desk").Phone(schema.PhoneFormatNational),
			)
		}))},
	}
}

func textDetails(t testing.TB) []conformance.Parts {
	return []conformance.Parts{
		{Form: new(formOf(t, func(p *story) *form.Form {
			return form.New(
				form.NewTextInput(&p.Fee).Mask(schema.Mask{Money: &schema.MaskMoney{Thousands: ",", Decimal: ".", Precision: 2}}).Prefix("$"),
				form.NewTextInput(&p.Slug).Mask(schema.Mask{Pattern: new("99-aaaa")}),
				form.NewTextInput(&p.Category).Datalist("Rust", "Laravel").Autocapitalize(schema.AutocapitalizeWords),
				form.NewTextInput(&p.Title).Copyable().MergeTags(form.Option("first_name", "First name")),
			)
		}))},
		{Form: new(formOf(t, func(p *story) *form.Form {
			return form.New(
				form.NewToggle(&p.Sponsored).Accepted(),
				form.NewTextarea(&p.Excerpt).Cols(40).WithoutGrammarly(),
			)
		}))},
		{Form: new(formOf(t, func(p *story) *form.Form {
			return form.New(
				form.NewColorPicker(&p.AccentColor).Swatches("#ef4444", "#f59e0b"),
				form.NewColorPicker(&p.Content).Format(schema.ColorFormatOKLCH).Alpha(),
			)
		}))},
	}
}

func moneyInput(t testing.TB) []conformance.Parts {
	return []conformance.Parts{
		{Form: new(formOf(t, func(p *story) *form.Form {
			return form.New(form.NewTextInput(&p.Fee).Money("USD"))
		}))},
		{Form: new(formOf(t, func(p *story) *form.Form {
			return form.New(form.NewTextInput(&p.ReadingTime).Label("Deposit").Money("KWD").MinorUnits())
		}))},
	}
}

func choiceDetails(t testing.TB) []conformance.Parts {
	return []conformance.Parts{
		{Form: new(shownFormOf(t, func(p *story) *form.Form {
			return form.New(form.NewCheckboxList(&p.Channels).
				Options(form.Option("web", "Website"), form.Option("newsletter", "Newsletter"), form.Option("print", "Print")).
				Descriptions(map[string]string{"print": "The quarterly issue."}).
				DisabledOptionsFunc(func(_ context.Context, channel string) bool { return channel == "print" }).
				Searchable().
				MaxItems(2).
				Columns(2).
				GridDirection(schema.GridDirectionColumn))
		}))},
		{Form: new(shownFormOf(t, func(p *story) *form.Form {
			return form.New(
				form.NewRadio(&p.Status).
					Options(form.Option("draft", "Draft"), form.Option("published", "Published"), form.Option("sent", "Sent")).
					DisabledOptionsFunc(func(_ context.Context, status string) bool { return status == "sent" }).
					Columns(3),
				form.NewToggleButtons(&p.Channels).
					Options(form.Option("web", "Website"), form.Option("newsletter", "Newsletter")).
					Icons(map[string]schema.Icon{"web": "globe", "newsletter": "mail"}).
					Tooltips(map[string]string{"web": "On the website", "newsletter": "In the newsletter"}).
					HiddenButtonLabels().
					Size(schema.ActionSizeSM).
					FullWidth(),
			)
		}))},
		{Form: new(formOf(t, func(p *story) *form.Form {
			return form.New(
				form.NewKeyValue(&p.Sources).WithoutEditingKeys().WithoutAdding().WithoutDeleting(),
				form.NewTagsInput(&p.Tags).
					TagPrefix("#").
					SplitKeys(schema.SplitKeyComma, schema.SplitKeySpace).
					Color(schema.ColorInfo).
					MaxItems(3),
			)
		}))},
	}
}

func timePicker(t testing.TB) []conformance.Parts {
	return []conformance.Parts{
		{Form: new(formOf(t, func(p *story) *form.Form {
			return form.New(form.NewTimePicker(&p.NewsletterAt).WithoutSeconds())
		}))},
	}
}

func timePickerSteps(t testing.TB) []conformance.Parts {
	return []conformance.Parts{
		{Form: new(formOf(t, func(p *story) *form.Form {
			return form.New(form.NewTimePicker(&p.NewsletterAt).MinutesStep(30).MinTime("07:00").MaxTime("10:00"))
		}))},
	}
}

func dateTimePickerCalendar(t testing.TB) []conformance.Parts {
	return []conformance.Parts{
		{Form: new(formOf(t, func(p *story) *form.Form {
			return form.New(
				form.NewDateTimePicker(&p.PublishedAt).Timezone("Europe/Paris").MinutesStep(15).PrefixIcon("calendar"),
				form.NewDatePicker(&p.EmbargoOn).
					FirstDayOfWeek(time.Monday).
					DisabledDates(date.Date{Year: 2026, Month: 12, Day: 25}),
				form.NewDateTimePicker(&p.CreatedAt).Native().Disabled(),
			)
		}))},
		{Form: new(formOf(t, func(p *story) *form.Form {
			return form.New(form.NewDateTimePicker(&p.LaunchPartyAt).WithoutTimezone())
		}))},
	}
}

func dateTimePickerWallTime(t testing.TB) []conformance.Parts {
	return []conformance.Parts{
		{Form: new(formOf(t, func(p *story) *form.Form {
			return form.New(form.NewDateTimePicker(&p.LaunchPartyAt).
				WithoutTimezone().
				WithoutSeconds().
				MinDate(date.Date{Year: 2026, Month: 1, Day: 1}).
				MaxDate(date.Date{Year: 2026, Month: 12, Day: 31}))
		}))},
	}
}

func dateRangePicker(t testing.TB) []conformance.Parts {
	return []conformance.Parts{
		{Form: new(formOf(t, func(p *meetup) *form.Form {
			return form.New(form.NewDateRangePicker(&p.StartsAt, &p.EndsAt).
				Label("When").
				HelperText("Venues book their rooms by the quarter hour.").
				Timezone("Asia/Ho_Chi_Minh").
				MinutesStep(15))
		}))},
		{Form: new(formOf(t, func(p *meetup) *form.Form {
			return form.New(form.NewDateRangePicker(&p.StartsAt, &p.EndsAt).
				Label("When").
				HiddenLabel().
				Timezone("Asia/Ho_Chi_Minh").
				MinutesStep(15))
		}))},
		{Form: new(formOf(t, func(p *meetup) *form.Form {
			return form.New(
				form.NewTextInput(&p.Title),
				form.NewDateRangePicker(&p.StartsAt, &p.EndsAt).
					WithoutSeconds().
					Timezone("Asia/Ho_Chi_Minh").
					VisibleOn(schema.OperationEdit).
					DisabledWhen(form.Field(&p.Title).Filled()),
			)
		}))},
	}
}

func slider(t testing.TB) []conformance.Parts {
	return []conformance.Parts{
		{Form: new(formOf(t, func(p *story) *form.Form {
			return form.New(
				form.NewSlider(&p.ReadingTime).MinValue(1).MaxValue(60).Step(1),
				form.NewSlider(&p.FeeRange).MinValue(0).MaxValue(500).Step(25),
			)
		}))},
	}
}

func codeEditor(t testing.TB) []conformance.Parts {
	return []conformance.Parts{
		{Form: new(formOf(t, func(p *story) *form.Form {
			return form.New(
				form.NewCodeEditor(&p.SchemaMarkup).Language(schema.LanguageJSON),
				form.NewCodeEditor(&p.Keywords),
			)
		}))},
	}
}
