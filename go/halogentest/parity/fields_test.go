package parity

import (
	"context"
	"encoding/json/jsontext"
	"maps"
	"testing"
	"time"

	"go.laravel.com/date"
	"go.laravel.com/db"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
)

func init() {
	maps.Copy(declarations, halogentest.Declarations{
		"forms/select":                     selectField,
		"forms/select-choices":             selectChoices,
		"forms/select-search-results":      selectSearchResults,
		"forms/tree-select":                treeSelect,
		"forms/checkbox-list":              checkboxList,
		"forms/radio":                      radio,
		"forms/toggle-buttons":             toggleButtons,
		"forms/tags-input":                 tagsInput,
		"forms/key-value":                  keyValue,
		"forms/color-picker":               colorPicker,
		"forms/text-details":               textDetails,
		"forms/money-input":                moneyInput,
		"forms/choice-details":             choiceDetails,
		"forms/time-picker":                timePicker,
		"forms/time-picker-steps":          timePickerSteps,
		"forms/date-time-picker-calendar":  dateTimePickerCalendar,
		"forms/date-time-picker-wall-time": dateTimePickerWallTime,
		"forms/date-range-picker":          dateRangePicker,
		"forms/slider":                     slider,
		"forms/code-editor":                codeEditor,
	})
}

// story is a story of the magazine with the fields that the choices, the
// pickers and the editors write.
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
	Keywords      *string                    `json:"keywords"`
	Category      *string                    `json:"category"`
	AccentColor   *string                    `json:"accent_color"`
	Content       *string                    `json:"content"`
	NewsletterAt  *string                    `json:"newsletter_at"`
	LaunchPartyAt *time.Time                 `json:"launch_party_at"`
	SchemaMarkup  *db.JSON[jsontext.Value]   `json:"schema_markup"`
	AuthorID      int64                      `json:"author_id"`
	Author        *staff                     `json:"author,omitzero" model:"belongs_to"`
}

// coauthored is a story written by several of the staff, its authors.
type coauthored struct {
	ID     int64   `json:"id"`
	Author []staff `json:"author,omitzero" model:"belongs_to_many"`
}

// meetup is an event of the magazine, from its start to its end.
type meetup struct {
	ID       int64     `json:"id"`
	Title    string    `json:"title"`
	StartsAt time.Time `json:"starts_at"`
	EndsAt   time.Time `json:"ends_at"`
}

// withProps returns a form's case with the props its page receives beside
// the form.
func withProps(formCase map[string]any, props map[string]any) map[string]any {
	formCase["props"] = props

	return formCase
}

func selectField(t testing.TB) []any {
	return []any{
		formCase("options with a default", halogen.OperationCreate,
			formOf(t, func(p *story) *form.Form {
				return form.New(form.NewSelect(&p.Status).
					Options(form.Option("draft", "Draft"), form.Option("review", "In review"), form.Option("published", "Published")).
					Default("draft").
					Required())
			}),
			none, role("combobox", "Status")),
		formCase("a searchable multiple select with bounds", halogen.OperationCreate,
			formOf(t, func(p *story) *form.Form {
				return form.New(form.NewSelect(&p.Tags).
					Options(form.Option("rust", "Rust"), form.Option("ops", "Operations"), form.Option("web", "Web")).
					Multiple().
					Searchable().
					MinItems(1).
					MaxItems(3))
			}),
			none, role("combobox", "Tags")),
		formCase("a yes or no select", halogen.OperationCreate,
			formOf(t, func(p *story) *form.Form {
				return form.New(form.NewSelect(&p.Sponsored).Boolean())
			}),
			none, role("combobox", "Sponsored")),
		formCase("option groups and a disabled option", halogen.OperationCreate,
			formOf(t, func(p *story) *form.Form {
				return form.New(form.NewSelect(&p.Category).
					OptionGroups(
						form.OptionGroup("Engineering", form.Option("rust", "Rust"), form.Option("web", "Web")),
						form.OptionGroup("Community", form.Option("events", "Events"), form.Option("jobs", "Jobs")),
					).
					DisabledOptionsFunc(func(category string) bool { return category == "jobs" }))
			}),
			none, role("combobox", "Category")),
		formCase("a relationship whose options the server searches, on the edit page", halogen.OperationEdit,
			formOf(t, func(p *story) *form.Form {
				return form.New(form.NewSelect(&p.AuthorID).Relationship(&p.Author, "name").Label("Author").Searchable().Preload())
			}),
			map[string]any{"author_id": 3}, role("combobox", "Author")),
		withProps(formCase("the records of a many-to-many relation, on the edit page", halogen.OperationEdit,
			formOf(t, func(p *coauthored) *form.Form {
				return form.New(form.NewBelongsToManySelect(&p.Author, "name").Label("Authors").Searchable())
			}),
			map[string]any{"author": []string{"3"}}, role("combobox", "Authors"), text("Ada Lovelace")),
			map[string]any{"optionLabels": map[string]any{"author": []map[string]any{{"value": "3", "label": "Ada Lovelace"}}}}),
		formCase("options that follow another field's value", halogen.OperationCreate,
			formOf(t, func(p *story) *form.Form {
				return form.New(
					form.NewSelect(&p.Status).Options(form.Option("draft", "Draft"), form.Option("published", "Published")),
					form.NewSelect(&p.Category).OptionsFunc(func(context.Context, []string) ([]schema.SelectOption, error) {
						return []schema.SelectOption{form.Option("rust", "Rust")}, nil
					}, &p.Status),
				)
			}),
			none, role("combobox", "Status"), role("combobox", "Category")),
	}
}

// selectSearchResults finds a category as the user types, and labels the
// category that the record holds.
func selectSearchResults(t testing.TB) []any {
	return []any{withProps(formCase("options that the server finds as the user types, on the edit page", halogen.OperationEdit,
		formOf(t, func(p *story) *form.Form {
			return form.New(form.NewSelect(&p.Category).
				SearchResultsFunc(func(_ context.Context, search string) ([]schema.SelectOption, error) {
					return []schema.SelectOption{form.Option(search, search)}, nil
				}).
				OptionLabelsFunc(func(_ context.Context, values []string) ([]schema.SelectOption, error) {
					var labelled []schema.SelectOption
					for _, value := range values {
						labelled = append(labelled, form.Option(value, value))
					}
					return labelled, nil
				}))
		}),
		map[string]any{"category": "rust"}, role("combobox", "Category")),
		map[string]any{"optionLabels": map[string]any{"category": "Rust"}})}
}

func selectChoices(t testing.TB) []any {
	return []any{
		formCase("options with descriptions and icons, its own messages, affixes and a list above it", halogen.OperationCreate,
			formOf(t, func(p *story) *form.Form {
				return form.New(form.NewSelect(&p.Status).
					Options(form.Option("draft", "Draft"), form.Option("published", "Published")).
					Descriptions(map[string]string{"draft": "Only the staff can read it."}).
					Icons(map[string]schema.Icon{"published": "globe"}).
					Searchable().
					SearchPrompt("Type a status").
					NoSearchResultsMessage("No such status.").
					Position(schema.SelectPositionTop).
					WithoutOptionLabelWrapping().
					Prefix("Now").
					SuffixIcon("info"))
			}),
			none, role("combobox", "Status"), text("Now")),
		formCase("a reorderable multiple select, on the edit page", halogen.OperationEdit,
			formOf(t, func(p *story) *form.Form {
				return form.New(form.NewSelect(&p.Tags).
					Options(form.Option("rust", "Rust"), form.Option("ops", "Operations")).
					Multiple().
					Reorderable())
			}),
			map[string]any{"tags": []string{"rust", "ops"}}, role("combobox", "Tags"), role("button", "Move Rust down")),
		withProps(formCase("a relationship with its avatars and the option forms its user may open, on the edit page", halogen.OperationEdit,
			formOf(t, func(p *story) *form.Form {
				return form.New(form.NewSelect(&p.AuthorID).
					Relationship(&p.Author, "name").
					Label("Author").
					OptionImageFunc(func(*staff) string { return "/storage/avatars/ada.png" }).
					SearchDebounce(500 * time.Millisecond))
			}),
			map[string]any{"author_id": 3}, role("combobox", "Author")),
			map[string]any{"optionLabels": map[string]any{"author_id": "Ada Lovelace"}}),
	}
}

func treeSelect(t testing.TB) []any {
	return []any{withProps(formCase("a tree of related records, on the edit page", halogen.OperationEdit,
		formOf(t, func(p *story) *form.Form {
			return form.New(form.NewTreeSelect(&p.AuthorID, &p.Author, "name", "id").Label("Mentor").Expanded())
		}),
		map[string]any{"author_id": 3}, role("button", "Mentor"), text("Ada Lovelace")),
		map[string]any{"optionLabels": map[string]any{"author_id": "Ada Lovelace"}})}
}

func checkboxList(t testing.TB) []any {
	return []any{formCase("options in columns that can all be checked at once", halogen.OperationEdit,
		formOf(t, func(p *story) *form.Form {
			return form.New(form.NewCheckboxList(&p.Channels).
				Options(form.Option("web", "Website"), form.Option("newsletter", "Newsletter"), form.Option("social", "Social media")).
				Columns(2).
				BulkToggleable())
		}),
		map[string]any{"channels": []string{"web"}},
		role("checkbox", "Website"), role("checkbox", "Newsletter"), role("checkbox", "Social media"),
	)}
}

func radio(t testing.TB) []any {
	return []any{formCase("options with descriptions, and a yes or no choice on one line", halogen.OperationCreate,
		formOf(t, func(p *story) *form.Form {
			return form.New(
				form.NewRadio(&p.Status).
					Options(form.Option("draft", "Draft"), form.Option("published", "Published")).
					Descriptions(map[string]string{"draft": "Only staff see it.", "published": "Everyone sees it."}).
					Default("draft"),
				form.NewRadio(&p.Sponsored).Boolean().Inline(),
			)
		}),
		none,
		role("radiogroup", "Status"), role("radio", "Draft"), text("Only staff see it."), role("radiogroup", "Sponsored"),
	)}
}

func toggleButtons(t testing.TB) []any {
	return []any{
		formCase("options with colors and icons, grouped", halogen.OperationCreate,
			formOf(t, func(p *story) *form.Form {
				return form.New(form.NewToggleButtons(&p.Status).
					Options(form.Option("draft", "Draft"), form.Option("published", "Published")).
					Colors(map[string]schema.Color{"draft": schema.ColorGray, "published": schema.ColorSuccess}).
					Icons(map[string]schema.Icon{"draft": "pencil", "published": "check"}).
					Grouped().
					Default("draft"))
			}),
			none, role("button", "Draft"), role("button", "Published")),
		formCase("several choices, and a yes or no choice", halogen.OperationCreate,
			formOf(t, func(p *story) *form.Form {
				return form.New(
					form.NewToggleButtons(&p.Channels).Options(form.Option("web", "Website"), form.Option("newsletter", "Newsletter")).Multiple(),
					form.NewToggleButtons(&p.Sponsored).Boolean(),
				)
			}),
			none, role("button", "Website"), role("button", "Newsletter")),
	}
}

func tagsInput(t testing.TB) []any {
	return []any{formCase("tags with suggestions, and tags kept as text", halogen.OperationEdit,
		formOf(t, func(p *story) *form.Form {
			return form.New(
				form.NewTagsInput(&p.Tags).Suggestions("rust", "ops", "web"),
				form.NewSeparatedTagsInput(&p.Keywords, ","),
			)
		}),
		map[string]any{"tags": []string{"rust"}, "keywords": []string{"async", "traits"}},
		role("combobox", "Tags"), role("combobox", "Keywords"), text("rust"), text("async"),
	)}
}

func keyValue(t testing.TB) []any {
	return []any{formCase("pairs with their labels and placeholders", halogen.OperationEdit,
		formOf(t, func(p *story) *form.Form {
			return form.New(form.NewKeyValue(&p.Sources).
				KeyLabel("Outlet").
				ValueLabel("Link").
				KeyPlaceholder("The Forge").
				ValuePlaceholder("https://"))
		}),
		map[string]any{"sources": map[string]string{"Rust blog": "https://blog.rust-lang.org"}},
		text("Outlet"), text("Link"), roleNamed("button", "forms.fields.key_value.add"),
	)}
}

func colorPicker(t testing.TB) []any {
	return []any{formCase("a color with a default", halogen.OperationCreate,
		formOf(t, func(p *story) *form.Form {
			return form.New(form.NewColorPicker(&p.AccentColor).Default("#f97316"))
		}),
		none, label("Accent color"),
	)}
}

func textDetails(t testing.TB) []any {
	return []any{
		formCase("a money mask, a pattern mask, suggestions, a copy button and a capitalized name", halogen.OperationEdit,
			formOf(t, func(p *story) *form.Form {
				return form.New(
					form.NewTextInput(&p.Fee).Mask(schema.Mask{Money: &schema.MaskMoney{Thousands: ",", Decimal: ".", Precision: 2}}).Prefix("$"),
					form.NewTextInput(&p.Slug).Mask(schema.Mask{Pattern: new("99-aaaa")}),
					form.NewTextInput(&p.Category).Datalist("Rust", "Laravel").Autocapitalize(schema.AutocapitalizeWords),
					form.NewTextInput(&p.Title).Copyable(),
				)
			}),
			map[string]any{"fee": 1250.5, "slug": "12-rust", "category": "Rust", "title": "Typed forms"},
			role("textbox", "Fee"), role("textbox", "Slug"), role("combobox", "Category"), role("button", "Copy Title")),
		formCase("an accepted toggle, and a narrow textarea that Grammarly leaves alone", halogen.OperationCreate,
			formOf(t, func(p *story) *form.Form {
				return form.New(
					form.NewToggle(&p.Sponsored).Accepted(),
					form.NewTextarea(&p.Excerpt).Cols(40).WithoutGrammarly(),
				)
			}),
			none, role("switch", "Sponsored"), role("textbox", "Excerpt")),
		formCase("an empty color with swatches, and a color in oklch with transparency", halogen.OperationCreate,
			formOf(t, func(p *story) *form.Form {
				return form.New(
					form.NewColorPicker(&p.AccentColor).Swatches("#ef4444", "#f59e0b"),
					form.NewColorPicker(&p.Content).Format(schema.ColorFormatOKLCH).Alpha(),
				)
			}),
			none, role("textbox", "Accent color"), roleNamed("button", "forms.fields.color.pick")),
	}
}

func moneyInput(t testing.TB) []any {
	return []any{formCase("an amount of money, read and grouped in the page's formatting locale beside its currency's symbol", halogen.OperationEdit,
		formOf(t, func(p *story) *form.Form {
			return form.New(form.NewTextInput(&p.Fee).Money("USD"))
		}),
		map[string]any{"fee": 1250.5}, role("spinbutton", "Fee"), text("$"),
	)}
}

func choiceDetails(t testing.TB) []any {
	return []any{
		formCase("checkboxes searched, described, bounded and filled down columns, with one disabled", halogen.OperationCreate,
			formOf(t, func(p *story) *form.Form {
				return form.New(form.NewCheckboxList(&p.Channels).
					Options(form.Option("web", "Website"), form.Option("newsletter", "Newsletter"), form.Option("print", "Print")).
					Descriptions(map[string]string{"print": "The quarterly issue."}).
					DisabledOptionsFunc(func(channel string) bool { return channel == "print" }).
					Searchable().
					MaxItems(2).
					Columns(2).
					GridDirection(schema.GridDirectionColumn))
			}),
			none, role("checkbox", "Website"), text("The quarterly issue."), role("searchbox", "Search Channels")),
		formCase("radios in columns with one disabled, and icon buttons explained by tooltips", halogen.OperationCreate,
			formOf(t, func(p *story) *form.Form {
				return form.New(
					form.NewRadio(&p.Status).
						Options(form.Option("draft", "Draft"), form.Option("published", "Published"), form.Option("sent", "Sent")).
						DisabledOptionsFunc(func(status string) bool { return status == "sent" }).
						Columns(3),
					form.NewToggleButtons(&p.Channels).
						Options(form.Option("web", "Website"), form.Option("newsletter", "Newsletter")).
						Icons(map[string]schema.Icon{"web": "globe", "newsletter": "mail"}).
						Tooltips(map[string]string{"web": "On the website", "newsletter": "In the newsletter"}).
						HiddenButtonLabels().
						Size(schema.ActionSizeSM).
						FullWidth(),
				)
			}),
			none, role("radio", "Sent"), role("button", "Website"), role("button", "Newsletter")),
		formCase("pairs whose keys are fixed, and tags with a prefix, split keys, a color and a limit", halogen.OperationEdit,
			formOf(t, func(p *story) *form.Form {
				return form.New(
					form.NewKeyValue(&p.Sources).WithoutEditingKeys().WithoutAdding().WithoutDeleting(),
					form.NewTagsInput(&p.Tags).
						TagPrefix("#").
						SplitKeys(schema.SplitKeyComma, schema.SplitKeySpace).
						Color(schema.ColorInfo).
						MaxItems(3),
				)
			}),
			map[string]any{"sources": map[string]string{"Docs": "https://laravel.com"}, "tags": []string{"rust"}},
			role("textbox", "Key 1"), role("combobox", "Tags"), text("#rust")),
	}
}

func timePicker(t testing.TB) []any {
	return []any{formCase("a time without seconds", halogen.OperationEdit,
		formOf(t, func(p *story) *form.Form {
			return form.New(form.NewTimePicker(&p.NewsletterAt).WithoutSeconds())
		}),
		map[string]any{"newsletter_at": "08:30:00"}, label("Newsletter at"),
	)}
}

func timePickerSteps(t testing.TB) []any {
	return []any{formCase("a time listed in 30-minute steps between bounds", halogen.OperationEdit,
		formOf(t, func(p *story) *form.Form {
			return form.New(form.NewTimePicker(&p.NewsletterAt).MinutesStep(30).MinTime("07:00").MaxTime("10:00"))
		}),
		map[string]any{"newsletter_at": "08:30:00"}, role("combobox", "Newsletter at"),
	)}
}

func dateTimePickerCalendar(t testing.TB) []any {
	return []any{
		formCase("a calendar on Monday with unavailable dates and an open month, and a time in 15-minute steps", halogen.OperationEdit,
			formOf(t, func(p *story) *form.Form {
				return form.New(
					form.NewDateTimePicker(&p.PublishedAt).Timezone("Europe/Paris").MinutesStep(15).PrefixIcon("calendar"),
					form.NewDatePicker(&p.EmbargoOn).
						FirstDayOfWeek(time.Monday).
						DisabledDates(date.Date{Year: 2026, Month: 12, Day: 25}).
						DefaultFocusedDate(date.Date{Year: 2026, Month: 12, Day: 1}).
						WithoutClosingOnDateSelection(),
					form.NewDateTimePicker(&p.CreatedAt).Native().Disabled(),
				)
			}),
			map[string]any{"published_at": "2026-11-02T09:30:00Z", "embargo_on": nil, "created_at": "2026-10-30T12:00:00Z"},
			label("Published at"), role("button", "Choose a date for Published at"), role("combobox", "Time of Published at"),
			label("Embargo on"), label("Created at")),
		formCase("a time in seconds, typed part by part", halogen.OperationEdit,
			formOf(t, func(p *story) *form.Form {
				return form.New(form.NewDateTimePicker(&p.LaunchPartyAt).WithoutTimezone())
			}),
			map[string]any{"launch_party_at": "2026-11-02T19:30:00"},
			label("Launch party at"), role("group", "Time of Launch party at")),
	}
}

func dateTimePickerWallTime(t testing.TB) []any {
	return []any{formCase("a wall time, which no time zone shifts, between bounds", halogen.OperationEdit,
		formOf(t, func(p *story) *form.Form {
			return form.New(form.NewDateTimePicker(&p.LaunchPartyAt).
				WithoutTimezone().
				WithoutSeconds().
				MinDate(date.Date{Year: 2026, Month: 1, Day: 1}).
				MaxDate(date.Date{Year: 2026, Month: 12, Day: 31}))
		}),
		map[string]any{"launch_party_at": "2026-11-02T19:30:00"}, label("Launch party at"),
	)}
}

func dateRangePicker(t testing.TB) []any {
	return []any{formCase("a range from a start to an end in one calendar, in 15-minute steps", halogen.OperationEdit,
		formOf(t, func(p *meetup) *form.Form {
			return form.New(form.NewDateRangePicker(&p.StartsAt, &p.EndsAt).
				Label("When").
				HelperText("Venues book their rooms by the quarter hour.").
				Timezone("Asia/Ho_Chi_Minh").
				MinutesStep(15))
		}),
		map[string]any{"starts_at": "2027-03-04T11:00:00Z", "ends_at": "2027-03-04T14:00:00Z"},
		role("group", "When"), label("Starts at"), label("Ends at"), role("button", "Choose a date for When"),
		role("combobox", "Time of Starts at"), role("combobox", "Time of Ends at"), text("Venues book their rooms by the quarter hour."),
	)}
}

func slider(t testing.TB) []any {
	return []any{formCase("a number in steps between bounds, and a range with a thumb for each end", halogen.OperationEdit,
		formOf(t, func(p *story) *form.Form {
			return form.New(
				form.NewSlider(&p.ReadingTime).MinValue(1).MaxValue(60).Step(1),
				form.NewSlider(&p.FeeRange).MinValue(0).MaxValue(500).Step(25),
			)
		}),
		map[string]any{"reading_time": 12, "fee_range": []float64{100, 250}},
		role("slider", "Reading time"), role("slider", "Low end of Fee range"), role("slider", "High end of Fee range"),
	)}
}

func codeEditor(t testing.TB) []any {
	return []any{formCase("JSON with its lines numbered, and plain text", halogen.OperationEdit,
		formOf(t, func(p *story) *form.Form {
			return form.New(
				form.NewCodeEditor(&p.SchemaMarkup).Language(schema.LanguageJSON),
				form.NewCodeEditor(&p.Keywords),
			)
		}),
		map[string]any{"schema_markup": "\"{\\n    \\\"@type\\\": \\\"Article\\\"\\n}\"", "keywords": "rust, admin"},
		role("textbox", "Schema markup"), role("textbox", "Keywords"),
	)}
}
