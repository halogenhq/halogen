package form_test

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"reflect"
	"slices"
	"strings"
	"testing"
	"time"

	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/langtest"
	"halogenhq.dev/halogen/internal/validate"
	"halogenhq.dev/halogen/schema"
)

type issue struct {
	ID          int64                      `json:"id"`
	Status      string                     `json:"status"`
	Slug        string                     `json:"slug"`
	TrackOpens  bool                       `json:"track_opens"`
	Channels    db.JSON[[]string]          `json:"channels"`
	Keywords    *string                    `json:"keywords"`
	Sources     db.JSON[map[string]string] `json:"sources"`
	Links       db.JSON[[][2]string]       `json:"links"`
	AccentColor *string                    `json:"accent_color"`
	SendAt      *string                    `json:"send_at"`
	LaunchAt    *time.Time                 `json:"launch_at"`
	StartsAt    time.Time                  `json:"starts_at"`
	EndsOn      date.Date                  `json:"ends_on"`
	FeeRange    *db.JSON[[2]float64]       `json:"fee_range"`
	Markup      *db.JSON[jsontext.Value]   `json:"markup"`
}

func bindIssue(t *testing.T, build func(i *issue) *form.Form) (bind.Form, error) {
	t.Helper()
	probe, i := bind.NewProbe[issue]()

	return build(i).BindForm(probe)
}

func mustBindIssue(t *testing.T, build func(i *issue) *form.Form) bind.Form {
	t.Helper()
	bound, err := bindIssue(t, build)
	if err != nil {
		t.Fatal(err)
	}

	return bound
}

func messages[V any](t *testing.T, input bind.Input, value V) []string {
	t.Helper()
	if input.WireType() != reflect.TypeFor[V]() {
		t.Fatalf("the %s field binds a %s, not a %s", input.Field.Column, input.WireType(), reflect.TypeFor[V]())
	}
	target := struct {
		Value V `json:"value"`
	}{value}
	invalid, err := validation.Validate(t.Context(), &target, rule.Field(&target.Value, input.Rules...))
	if err != nil {
		t.Fatal(err)
	}

	return invalid.Messages("value")
}

func component(t *testing.T, bound bind.Form, i int) map[string]any {
	t.Helper()
	data, err := json.Marshal(bound.Schema.Components[i])
	if err != nil {
		t.Fatal(err)
	}
	var props map[string]any
	if err := json.Unmarshal(data, &props); err != nil {
		t.Fatal(err)
	}

	return props
}

func TestAChoiceTakesOnlyItsEnabledOptions(t *testing.T) {
	bound := mustBindIssue(t, func(i *issue) *form.Form {
		return form.New(
			form.NewRadio(&i.Status).
				Options(form.Option("draft", "Draft"), form.Option("sent", "Sent")).
				DisabledOptionsFunc(func(_ context.Context, status string) bool { return status == "sent" }),
			form.NewCheckboxList(&i.Channels).Options(form.Option("web", "Website"), form.Option("print", "Print")),
		)
	})
	for status, valid := range map[string]bool{"draft": true, "sent": false, "gone": false} {
		if got := messages(t, bound.Inputs[0], status); (len(got) == 0) != valid {
			t.Errorf("the radio answers %q with %v", status, got)
		}
	}
	if got := messages(t, bound.Inputs[1], []string{"web", "print"}); len(got) != 0 {
		t.Errorf("the checkbox list refuses its own options: %v", got)
	}
	if got := messages(t, bound.Inputs[1], []string{"web", "radio"}); !slices.Contains(got, "The selected value is invalid.") {
		t.Errorf("the checkbox list answers an unknown channel with %v", got)
	}
}

func TestABooleanChoiceTakesOnlyItsEnabledAnswer(t *testing.T) {
	isTrue := func(_ context.Context, value string) bool { return value == "true" }
	for name, test := range map[string]struct {
		build     func(i *issue) *form.Form
		takesTrue bool
	}{
		"radio": {build: func(i *issue) *form.Form {
			return form.New(form.NewRadio(&i.TrackOpens).Boolean().DisabledOptionsFunc(isTrue))
		}},
		"toggle buttons": {build: func(i *issue) *form.Form {
			return form.New(form.NewToggleButtons(&i.TrackOpens).Boolean().DisabledOptionsFunc(isTrue))
		}},
		"nothing disabled": {takesTrue: true, build: func(i *issue) *form.Form {
			return form.New(form.NewRadio(&i.TrackOpens).Boolean())
		}},
	} {
		t.Run(name, func(t *testing.T) {
			input := mustBindIssue(t, test.build).Inputs[0]
			if got := messages(t, input, true); (len(got) == 0) != test.takesTrue {
				t.Errorf("true answers %v", got)
			}
			if got := messages(t, input, false); len(got) != 0 {
				t.Errorf("false is refused: %v", got)
			}
		})
	}
}

// A reader who isn't an editor may not choose print.
type editorKey struct{}

func mayNotSend(ctx context.Context, status string) bool {
	return status == "sent" && ctx.Value(editorKey{}) == nil
}

func TestAChoiceDisablesTheOptionsThatTheRequestsUserMayNotChoose(t *testing.T) {
	draft, sent, lost := form.Option("draft", "Draft"), form.Option("sent", "Sent"), form.Option("lost", "Lost")
	writer, editor := t.Context(), context.WithValue(t.Context(), editorKey{}, true)
	for name, test := range map[string]struct {
		build            func(i *issue) form.Component
		writers, editors []any
	}{
		"a select": {func(i *issue) form.Component {
			return form.NewSelect(&i.Status).Options(draft).OptionGroups(form.NewOptionGroup("Closed", sent, lost)).DisabledOptions("lost").DisabledOptionsFunc(mayNotSend)
		}, []any{"sent", "lost"}, []any{"lost"}},
		"a radio": {func(i *issue) form.Component {
			return form.NewRadio(&i.Status).Options(draft, sent).DisabledOptionsFunc(mayNotSend)
		}, []any{"sent"}, nil},
		"toggle buttons": {func(i *issue) form.Component {
			return form.NewToggleButtons(&i.Status).Options(draft, sent).DisabledOptionsFunc(mayNotSend)
		}, []any{"sent"}, nil},
	} {
		t.Run(name, func(t *testing.T) {
			bound := mustBindIssue(t, func(i *issue) *form.Form { return form.New(test.build(i)) })
			for ctx, disabled := range map[context.Context][]any{writer: test.writers, editor: test.editors} {
				shown, err := bind.Adjust(ctx, bound.Adjustments, bound.Schema)
				if err != nil {
					t.Fatal(err)
				}
				if got, _ := component(t, bind.Form{Schema: shown}, 0)["disabledOptions"].([]any); !slices.Equal(got, disabled) {
					t.Errorf("the field disables %v, not %v", got, disabled)
				}
				for _, status := range []string{"draft", "sent", "lost"} {
					target := struct {
						Value string `json:"value"`
					}{status}
					invalid, err := validation.Validate(ctx, &target, rule.Field(&target.Value, bound.Inputs[0].Rules...))
					if err != nil {
						t.Fatal(err)
					}
					offered := status != "lost" && !slices.Contains(disabled, any(status))
					if got := len(invalid.Messages("value")) == 0; got != offered {
						t.Errorf("the field takes %s: %v, not %v", status, got, offered)
					}
				}
			}
		})
	}
}

func TestACheckboxListDisablesTheOptionsThatTheRequestsUserMayNotCheck(t *testing.T) {
	bound := mustBindIssue(t, func(i *issue) *form.Form {
		return form.New(form.NewCheckboxList(&i.Channels).
			Options(form.Option("web", "Website")).
			OptionGroups(form.NewOptionGroup("Paper", form.Option("print", "Print"), form.Option("flyer", "Flyer"))).
			DisabledOptionsFunc(func(ctx context.Context, channel string) bool {
				return channel == "print" && ctx.Value(editorKey{}) == nil
			}))
	})
	shown := func(ctx context.Context) map[string]any {
		form, err := bind.Adjust(ctx, bound.Adjustments, bound.Schema)
		if err != nil {
			t.Fatal(err)
		}
		return component(t, bind.Form{Schema: form}, 0)
	}
	checked := func(ctx context.Context, channels ...string) []string {
		target := struct {
			Value []string `json:"value"`
		}{channels}
		invalid, err := validation.Validate(ctx, &target, rule.Field(&target.Value, bound.Inputs[0].Rules...))
		if err != nil {
			t.Fatal(err)
		}
		return invalid.Messages("value")
	}
	writer, editor := t.Context(), context.WithValue(t.Context(), editorKey{}, true)

	list := shown(writer)
	if groups, _ := list["optionGroups"].([]any); len(groups) != 1 || list["disabledOptions"] == nil {
		t.Errorf("the writer's list is %v", list)
	}
	if disabled, _ := list["disabledOptions"].([]any); len(disabled) != 1 || disabled[0] != "print" {
		t.Errorf("the writer may not check %v", disabled)
	}
	if _, ok := shown(editor)["disabledOptions"]; ok {
		t.Error("the editor's list disables an option")
	}
	if got := checked(writer, "web", "flyer"); len(got) != 0 {
		t.Errorf("the writer may not check a grouped option: %v", got)
	}
	if got := checked(writer, "web", "print"); !slices.Contains(got, "The selected value is invalid.") {
		t.Errorf("the writer checks print: %v", got)
	}
	if got := checked(editor, "print"); len(got) != 0 {
		t.Errorf("the editor may not check print: %v", got)
	}
	if got := checked(editor, "fax"); len(got) == 0 {
		t.Error("the editor checks an option that the list doesn't offer")
	}
}

func noOptions(context.Context, []string) ([]schema.SelectOption, error) { return nil, nil }

func TestAChoiceRefusesWhatItsColumnCantHold(t *testing.T) {
	tests := map[string]struct {
		build func(i *issue) *form.Form
		want  string
	}{
		"hidden labels without icons and tooltips": {
			func(i *issue) *form.Form {
				return form.New(form.NewToggleButtons(&i.Status).
					Options(form.Option("draft", "Draft"), form.Option("sent", "Sent")).
					Icons(map[string]schema.Icon{"draft": "pencil", "sent": "send"}).
					HiddenButtonLabels())
			},
			`the option "draft" of the status toggle buttons hides its label`,
		},
		"a yes or no choice over text": {
			func(i *issue) *form.Form { return form.New(form.NewRadio(&i.Status).Boolean()) },
			"needs a bool column",
		},
		"a description of no option": {
			func(i *issue) *form.Form {
				return form.New(form.NewRadio(&i.Status).
					Options(form.Option("draft", "Draft")).
					Descriptions(map[string]string{"sent": "Gone to the readers."}))
			},
			"sent",
		},
		"tags in a text column with no separator": {
			func(i *issue) *form.Form { return form.New(form.NewTagsInput(&i.Keywords)) },
			"use a list column",
		},
		"a separator of whitespace": {
			func(i *issue) *form.Form { return form.New(form.NewSeparatedTagsInput(&i.Keywords, " ")) },
			"must hold more than whitespace",
		},
		"only suggested tags with no suggestion": {
			func(i *issue) *form.Form { return form.New(form.NewTagsInput(&i.Channels).WithoutNewTags()) },
			"the channels tags input takes only the tags that it suggests, and suggests none",
		},
		"a radio without options": {
			func(i *issue) *form.Form { return form.New(form.NewRadio(&i.Status)) },
			"the status radio names no source of options: call Options, EnumOptions, Boolean or OptionsFunc",
		},
		"a checkbox list without options": {
			func(i *issue) *form.Form { return form.New(form.NewCheckboxList(&i.Channels)) },
			"the channels checkbox list names no source of options: call Options, EnumOptions, OptionGroups or OptionsFunc",
		},
		"toggle buttons without options": {
			func(i *issue) *form.Form { return form.New(form.NewToggleButtons(&i.Status)) },
			"the status toggle buttons name no source of options: call Options, EnumOptions, Boolean or OptionsFunc",
		},
		"options of two sources": {
			func(i *issue) *form.Form {
				return form.New(form.NewRadio(&i.Status).Options(form.Option("draft", "Draft")).OptionsFunc(noOptions, &i.Slug))
			},
			"the status field finds its options with OptionsFunc, which takes no others and disables none",
		},
		"a disabled option of another field's": {
			func(i *issue) *form.Form {
				return form.New(form.NewCheckboxList(&i.Channels).OptionsFunc(noOptions, &i.Slug).
					DisabledOptionsFunc(func(context.Context, string) bool { return true }))
			},
			"the channels field finds its options with OptionsFunc, which takes no others and disables none",
		},
		"options that depend on no field": {
			func(i *issue) *form.Form { return form.New(form.NewToggleButtons(&i.Status).OptionsFunc(noOptions)) },
			"the status field: OptionsFunc names no field that the options depend on",
		},
		"hidden labels of another field's options": {
			func(i *issue) *form.Form {
				return form.New(form.NewToggleButtons(&i.Status).OptionsFunc(noOptions, &i.Slug).HiddenButtonLabels())
			},
			"the status toggle buttons hide their labels, but OptionsFunc gives no icon",
		},
		"a value in two calls": {
			func(i *issue) *form.Form {
				return form.New(form.NewRadio(&i.Status).Options(form.Option("draft", "Draft")).Options(form.Option("draft", "Again")))
			},
			"draft",
		},
	}
	for name, test := range tests {
		t.Run(name, func(t *testing.T) {
			_, err := bindIssue(t, test.build)
			if err == nil || !strings.Contains(err.Error(), test.want) {
				t.Errorf("the error is %v, not one that says %q", err, test.want)
			}
		})
	}
}

func TestAChoiceStartsWithAnOptionThatItCanChoose(t *testing.T) {
	email, sms := form.Option("email", "Email"), form.Option("sms", "SMS")
	for name, test := range map[string]struct {
		build func(i *issue, start string) form.Component
		field string
	}{
		"a select": {func(i *issue, start string) form.Component {
			return form.NewSelect(&i.Status).Options(email, sms).DisabledOptions("sms").Default(start)
		}, "status"},
		"a select of several": {func(i *issue, start string) form.Component {
			return form.NewSelect(&i.Channels).Multiple().Options(email).Default([]string{"email", start})
		}, "channels"},
		"a radio": {func(i *issue, start string) form.Component {
			return form.NewRadio(&i.Status).Options(email).Default(start)
		}, "status"},
		"toggle buttons": {func(i *issue, start string) form.Component {
			return form.NewToggleButtons(&i.Status).Options(email).Default(start)
		}, "status"},
		"a checkbox list": {func(i *issue, start string) form.Component {
			return form.NewCheckboxList(&i.Channels).Options(email).Default("email", start)
		}, "channels"},
	} {
		for start, want := range map[string]string{
			"email": "",
			"sms":   "the " + test.field + ` field starts with "sms", which is none of the options that it can choose: add the option, or start with another`,
		} {
			got := ""
			if _, err := bindIssue(t, func(i *issue) *form.Form { return form.New(test.build(i, start)) }); err != nil {
				_, got, _ = strings.Cut(err.Error(), ": ")
			}
			if got != want {
				t.Errorf("%s that starts with %s: %q, not %q", name, start, got, want)
			}
		}
	}
}

func TestAChoicesOptionsAddUpAcrossCalls(t *testing.T) {
	bound := mustBindIssue(t, func(i *issue) *form.Form {
		return form.New(
			form.NewSelect(&i.Status).Options(form.Option("draft", "Draft")).Options(form.Option("sent", "Sent")),
			form.NewRadio(&i.Slug).Options(form.Option("draft", "Draft")).Options(form.Option("sent", "Sent")),
			form.NewCheckboxList(&i.Channels).Options(form.Option("web", "Website")).Options(form.Option("print", "Print")),
			form.NewToggleButtons(&i.SendAt).Options(form.Option("draft", "Draft")).Options(form.Option("sent", "Sent")),
		)
	})
	for i := range bound.Inputs {
		options, _ := component(t, bound, i)["options"].([]any)
		if len(options) != 2 {
			t.Errorf("the %s field offers %v, want the options of both calls", bound.Inputs[i].Field.Column, options)
		}
	}
	if got := messages(t, bound.Inputs[1], "sent"); len(got) != 0 {
		t.Errorf("the radio refuses the option of its second call: %v", got)
	}
}

func TestAChoiceWhoseSourceGivesNoOptionBootsAndTakesNoValue(t *testing.T) {
	bound := mustBindIssue(t, func(i *issue) *form.Form {
		return form.New(form.NewSelect(&i.Status).Options(), form.NewRadio(&i.Slug).Options())
	})
	for i := range bound.Inputs {
		if got := messages(t, bound.Inputs[i], "draft"); len(got) == 0 {
			t.Errorf("the %s field takes a value that no option has", bound.Inputs[i].Field.Column)
		}
	}
}

func TestAChoicesDetailsMayComeBeforeItsOptions(t *testing.T) {
	radio := mustBindIssue(t, func(i *issue) *form.Form {
		return form.New(form.NewRadio(&i.Status).
			Descriptions(map[string]string{"sent": "Gone to the readers."}).
			Options(form.Option("draft", "Draft"), form.Option("sent", "Sent")))
	})
	descriptions, _ := component(t, radio, 0)["descriptions"].(map[string]any)
	if descriptions["sent"] != "Gone to the readers." {
		t.Errorf("the radio's descriptions are %v", descriptions)
	}
	mustBindIssue(t, func(i *issue) *form.Form {
		return form.New(form.NewToggleButtons(&i.Status).
			HiddenButtonLabels().
			Icons(map[string]schema.Icon{"draft": "pencil", "sent": "send"}).
			Tooltips(map[string]string{"draft": "Not sent yet", "sent": "Gone to the readers"}).
			Options(form.Option("draft", "Draft"), form.Option("sent", "Sent")))
	})
}

func TestASwitchOrACheckboxIsntBothAcceptedAndDeclined(t *testing.T) {
	for name, build := range map[string]func(i *issue) *form.Form{
		"toggle":   func(i *issue) *form.Form { return form.New(form.NewToggle(&i.TrackOpens).Accepted().Declined()) },
		"checkbox": func(i *issue) *form.Form { return form.New(form.NewCheckbox(&i.TrackOpens).Accepted().Declined()) },
	} {
		if _, err := bindIssue(t, build); err == nil || !strings.Contains(err.Error(), "keep Accepted or Declined") {
			t.Errorf("the %s's error is %v", name, err)
		}
	}
}

func TestAPatternMaskMatchesTheSameTextOnTheServer(t *testing.T) {
	bound := mustBindIssue(t, func(i *issue) *form.Form {
		return form.New(form.NewTextInput(&i.Slug).Mask(schema.Mask{Pattern: new("99-aaaa")}))
	})
	if got, want := component(t, bound, 0)["pattern"], `^[0-9][0-9]\u{2d}[A-Za-z][A-Za-z][A-Za-z][A-Za-z]$`; got != want {
		t.Errorf("the browser's pattern is %v, not %s", got, want)
	}
	for slug, valid := range map[string]bool{"12-rust": true, "12_rust": false, "12-rus7": false, "12-rusty": false} {
		if got := messages(t, bound.Inputs[0], slug); (len(got) == 0) != valid {
			t.Errorf("the server answers %q with %v", slug, got)
		}
	}
}

func TestSeparatedTagsAreWrittenAsTextAndReadAsTags(t *testing.T) {
	input := mustBindIssue(t, func(i *issue) *form.Form {
		return form.New(form.NewSeparatedTagsInput(&i.Keywords, ","))
	}).Inputs[0]
	column := reflect.New(reflect.TypeFor[*string]()).Elem()
	var tags []string
	for _, tag := range []string{" async ", " ", "traits"} {
		tags = append(tags, input.Clean(context.Background(), tag).(string))
	}
	if err := input.Dehydrate(reflect.ValueOf(tags), column); err != nil {
		t.Fatal(err)
	}
	if got := column.Interface().(*string); got == nil || *got != "async,traits" {
		t.Errorf("the tags are written as %v", got)
	}
	if err := input.Dehydrate(reflect.ValueOf([]string{}), column); err != nil {
		t.Fatal(err)
	}
	if !column.IsNil() {
		t.Errorf("no tags are written as %q, not as null", *column.Interface().(*string))
	}
	read, err := input.Format(jsontext.Value(`"async, traits"`))
	if err != nil {
		t.Fatal(err)
	}
	if string(read) != `["async","traits"]` {
		t.Errorf("the text is read as %s", read)
	}
}

func TestTheDefaultOfSeparatedTagsIsTheirListWrittenAsText(t *testing.T) {
	bound := mustBindIssue(t, func(i *issue) *form.Form {
		return form.New(form.NewSeparatedTagsInput(&i.Keywords, ",").Default("rust", "go"))
	})
	if got := component(t, bound, 0)["default"]; !reflect.DeepEqual(got, []any{"rust", "go"}) {
		t.Errorf("the form's default is %v, not the tags rust and go", got)
	}
	input := bound.Inputs[0]
	var tags []string
	if err := json.Unmarshal(input.Default, &tags); err != nil {
		t.Fatal(err)
	}
	column := reflect.New(reflect.TypeFor[*string]()).Elem()
	if err := input.Dehydrate(reflect.ValueOf(tags), column); err != nil {
		t.Fatal(err)
	}
	if got := column.Interface().(*string); got == nil || *got != "rust,go" {
		t.Errorf("the default is written as %v", got)
	}
}

func TestAListFieldOverAColumnThatHoldsNoListSaysSoOnce(t *testing.T) {
	for name, build := range map[string]func(i *issue) *form.Form{
		"checkbox list": func(i *issue) *form.Form {
			return form.New(form.NewCheckboxList(&i.Status).Options(form.Option("web", "Website")))
		},
		"key-value": func(i *issue) *form.Form { return form.New(form.NewKeyValue(&i.Channels)) },
	} {
		_, err := bindIssue(t, build)
		if err == nil || !strings.Contains(err.Error(), "can't hold") || strings.Contains(err.Error(), "the default of") {
			t.Errorf("the %s's error is %v, not its column's alone", name, err)
		}
	}
}

func TestPairsAndListsInAJSONColumnBindAsTheirValues(t *testing.T) {
	bound := mustBindIssue(t, func(i *issue) *form.Form {
		return form.New(form.NewKeyValue(&i.Sources), form.NewTagsInput(&i.Channels).MaxItems(2))
	})
	if got := bound.Inputs[0].WireType(); got != reflect.TypeFor[map[string]string]() {
		t.Errorf("the pairs bind a %s", got)
	}
	column := reflect.New(reflect.TypeFor[db.JSON[map[string]string]]()).Elem()
	if err := bound.Inputs[0].Dehydrate(reflect.ValueOf(map[string]string{"Docs": "https://laravel.com"}), column); err != nil {
		t.Fatal(err)
	}
	if got := column.Interface().(db.JSON[map[string]string]).V["Docs"]; got != "https://laravel.com" {
		t.Errorf("the pairs are written as %v", column.Interface())
	}
	if got := messages(t, bound.Inputs[1], []string{"web", "print", "radio"}); len(got) == 0 {
		t.Error("three tags pass a limit of two")
	}
}

func TestPairsInAListKeepTheirOrder(t *testing.T) {
	bound := mustBindIssue(t, func(i *issue) *form.Form {
		return form.New(form.NewKeyValue(&i.Links).WithoutReorderingButtons(), form.NewKeyValue(&i.Sources))
	})
	if props := component(t, bound, 0); props["reorderable"] != true || props["withoutReorderingButtons"] != true {
		t.Errorf("the list's pairs reorder with %v", props)
	}
	if props := component(t, bound, 1); props["reorderable"] != nil {
		t.Errorf("a map's pairs reorder with %v", props["reorderable"])
	}
	if got := string(bound.Inputs[0].Default); got != "[]" {
		t.Errorf("the list starts as %s", got)
	}
	pairs := [][2]string{{"Docs", "https://laravel.com"}, {"API", "https://api.laravel.com"}}
	column := reflect.New(reflect.TypeFor[db.JSON[[][2]string]]()).Elem()
	if err := bound.Inputs[0].Dehydrate(reflect.ValueOf(pairs), column); err != nil {
		t.Fatal(err)
	}
	if got := column.Interface().(db.JSON[[][2]string]).V; !reflect.DeepEqual(got, pairs) {
		t.Errorf("the pairs are written as %v", got)
	}
	_, err := bindIssue(t, func(i *issue) *form.Form { return form.New(form.NewKeyValue(&i.Sources).WithoutReorderingButtons()) })
	if err == nil || !strings.Contains(err.Error(), "whose pairs keep no order") {
		t.Errorf("a map leaves out buttons that it hasn't: %v", err)
	}
}

type section struct {
	ID       int64    `json:"id"`
	Name     string   `json:"name"`
	ParentID *int64   `json:"parent_id"`
	Parent   *section `json:"parent,omitzero" model:"belongs_to"`
}

func TestATreeSelectLeavesOutTheRecordOfItsOwnModelAlone(t *testing.T) {
	probe, s := bind.NewProbe[section]()
	bound, err := form.New(form.NewTreeSelect(&s.ParentID, &s.Parent, &s.Parent.Name, &s.Parent.ParentID).IgnoreRecord()).BindForm(probe)
	if err != nil {
		t.Fatal(err)
	}
	if got := component(t, bound, 0)["relationship"].(map[string]any)["ignoreRecord"]; got != true {
		t.Errorf("the tree's relationship ignores the record: %v", got)
	}
	probe, st := bind.NewProbe[story]()
	_, err = form.New(form.NewTreeSelect(&st.AuthorID, &st.Author, &st.Author.Name, &st.Author.ID).IgnoreRecord()).BindForm(probe)
	if err == nil || !strings.Contains(err.Error(), "drop IgnoreRecord") {
		t.Errorf("a tree of another model ignores the record with %v", err)
	}
}

func TestARelationshipSelectLeavesOutTheRecordOfItsOwnModelAlone(t *testing.T) {
	probe, s := bind.NewProbe[section]()
	bound, err := form.New(form.NewSelect(&s.ParentID).Relationship(&s.Parent, &s.Parent.Name).IgnoreRecord()).BindForm(probe)
	if err != nil {
		t.Fatal(err)
	}
	if got := component(t, bound, 0)["relationship"].(map[string]any)["ignoreRecord"]; got != true || !bound.Inputs[0].IgnoresRecord {
		t.Errorf("the select's relationship ignores the record: %v", got)
	}
	probe, st := bind.NewProbe[story]()
	_, err = form.New(form.NewSelect(&st.AuthorID).Relationship(&st.Author, &st.Author.Name).IgnoreRecord()).BindForm(probe)
	if err == nil || !strings.Contains(err.Error(), "drop IgnoreRecord") {
		t.Errorf("a select of another model ignores the record with %v", err)
	}
}

func TestToggleButtonsOfSeveralOptionsTakeAListColumn(t *testing.T) {
	if _, err := bindIssue(t, func(i *issue) *form.Form {
		return form.New(form.NewToggleButtons(&i.Channels).Multiple().Options(form.Option("email", "Email")))
	}); err != nil {
		t.Error(err)
	}
	_, err := bindIssue(t, func(i *issue) *form.Form {
		return form.New(form.NewToggleButtons(&i.Status).Multiple().Options(form.Option("draft", "Draft")))
	})
	if err == nil || !strings.Contains(err.Error(), "needs a list column") {
		t.Errorf("toggle buttons of several options over text boot with %v", err)
	}
}

type channel string

const (
	channelEmail channel = "email"
	channelSMS   channel = "sms"
)

var channels = langtest.Words{"Email": "Thư điện tử", "Text message": "Tin nhắn", "To a phone.": "Đến điện thoại."}

func (c channel) Label() i18n.Label {
	return i18n.LabelOf(map[channel]string{channelEmail: "Email", channelSMS: "Text message"}[c])
}

func TestOptionsFromACatalogReadInEachRequest(t *testing.T) {
	bound := mustBindIssue(t, func(i *issue) *form.Form {
		return form.New(
			form.NewSelect(&i.Status).EnumOptions(channelEmail, channelSMS).Descriptions(map[string]i18n.Label{"sms": i18n.LabelOf("To a phone.")}),
			form.NewCheckboxList(&i.Channels).Options(form.Option("email", i18n.LabelOf("Email")), form.Option("sms", i18n.LabelOf("Text message"))),
		)
	})
	labels := func(at bind.Form, i int) []string {
		var options []schema.SelectOption
		if err := json.Unmarshal(at.Schema.Components[i].Props["options"], &options); err != nil {
			t.Fatal(err)
		}
		var words []string
		for _, option := range options {
			words = append(words, option.Label)
			if option.Description != nil {
				words = append(words, *option.Description)
			}
		}
		return words
	}
	if got := slices.Concat(labels(bound, 0), labels(bound, 1)); !slices.Equal(got, []string{"Email", "Text message", "To a phone.", "Email", "Text message"}) {
		t.Errorf("the options at boot are %q", got)
	}
	adjusted, err := bind.Adjust(channels.In(t, "vi"), bound.Adjustments, bound.Schema)
	if err != nil {
		t.Fatal(err)
	}
	vi := bound
	vi.Schema = adjusted
	if got := slices.Concat(labels(vi, 0), labels(vi, 1)); !slices.Equal(got, []string{"Thư điện tử", "Tin nhắn", "Đến điện thoại.", "Thư điện tử", "Tin nhắn"}) {
		t.Errorf("the options in vi are %q", got)
	}
}

func TestMarkdownFromACatalogRendersInEachRequestAsSafely(t *testing.T) {
	hints := langtest.Words{"Set on **import**": "Đặt khi **nhập**<script>alert(1)</script>"}
	bound := mustBindIssue(t, func(i *issue) *form.Form {
		return form.New(form.NewTextInput(&i.Slug).Hint(form.Markdown("Set on **import**")).HelperText(form.Markdown("Use **https**.")))
	})
	html := func(components []schema.Component, prop string) string {
		var html string
		if err := json.Unmarshal(components[0].Props[prop], &html); err != nil {
			t.Fatal(err)
		}
		return html
	}
	if got := html(bound.Schema.Components, "hintHtml"); got != "Set on <strong>import</strong>" {
		t.Errorf("the hint at boot is %q", got)
	}
	adjusted, err := bind.Adjust(hints.In(t, "vi"), bound.Adjustments, bound.Schema)
	if err != nil {
		t.Fatal(err)
	}
	// The catalog's entry renders as safely as the host's own Markdown: no script survives.
	if got := html(adjusted.Components, "hintHtml"); got != "Đặt khi <strong>nhập</strong>" {
		t.Errorf("the hint in vi is %q", got)
	}
	if got := html(adjusted.Components, "helperTextHtml"); got != "Use <strong>https</strong>." {
		t.Errorf("the helper text in vi is %q", got)
	}
}

func TestMergeTagsFromACatalogReadInEachRequest(t *testing.T) {
	offered := []form.SelectOption{form.Option("channel", i18n.LabelOf("Email")), form.Option("first_name", "First name")}
	for name, build := range map[string]func(i *issue) *form.Form{
		"rich editor": func(i *issue) *form.Form { return form.New(form.NewRichEditor(&i.Slug).MergeTags(offered...)) },
		"text input":  func(i *issue) *form.Form { return form.New(form.NewTextInput(&i.Slug).MergeTags(offered...)) },
	} {
		bound := mustBindIssue(t, build)
		tags := func(components []schema.Component) []schema.MergeTag {
			var tags []schema.MergeTag
			if err := json.Unmarshal(components[0].Props["mergeTags"], &tags); err != nil {
				t.Fatal(err)
			}
			return tags
		}
		if got, want := tags(bound.Schema.Components), []schema.MergeTag{{Name: "channel", Label: "Email"}, {Name: "first_name", Label: "First name"}}; !slices.Equal(got, want) {
			t.Errorf("the merge tags of the %s at boot are %+v, not %+v", name, got, want)
		}
		adjusted, err := bind.Adjust(channels.In(t, "vi"), bound.Adjustments, bound.Schema)
		if err != nil {
			t.Fatal(err)
		}
		if got, want := tags(adjusted.Components), []schema.MergeTag{{Name: "channel", Label: "Thư điện tử"}, {Name: "first_name", Label: "First name"}}; !slices.Equal(got, want) {
			t.Errorf("the merge tags of the %s in vi are %+v, not %+v", name, got, want)
		}
	}
}

func TestATextInputRefusesAMergeTagThatItDoesNotOffer(t *testing.T) {
	input := mustBindIssue(t, func(i *issue) *form.Form {
		return form.New(form.NewTextInput(&i.Slug).MergeTags(form.Option("first_name", "First name")))
	}).Inputs[0]
	for text, want := range map[string][]string{
		"Hi {{ first_name }}, {{first_name}}": nil,
		"Braces {{ }} and { old }":            nil,
		"Hi {{first_name}}, {{old}}":          {"The value field doesn't take the merge tag {{ old }}."},
	} {
		if got := messages(t, input, text); !slices.Equal(got, want) {
			t.Errorf("%s: the input answers %v, not %v", text, got, want)
		}
	}
}

func TestMergeTagsThatAnInputCannotHoldFailTheBoot(t *testing.T) {
	type contact struct {
		ID     int64  `json:"id"`
		Serial int64  `json:"serial"`
		Email  string `json:"email"`
	}
	firstName, unnamed := form.Option("first_name", "First name"), form.Option("", "First name")
	for want, build := range map[string]func(c *contact) form.Component{
		"the serial field is a number, which MergeTags can't fill":      func(c *contact) form.Component { return form.NewTextInput(&c.Serial).MergeTags(firstName) },
		"the email field takes an email address, which no merge tag is": func(c *contact) form.Component { return form.NewTextInput(&c.Email).Email().MergeTags(firstName) },
		"the email field has a merge tag without a name":                func(c *contact) form.Component { return form.NewTextInput(&c.Email).MergeTags(unnamed) },
	} {
		probe, c := bind.NewProbe[contact]()
		_, err := form.New(build(c)).BindForm(probe)
		if err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("the merge tags boot with %v, not %q", err, want)
		}
	}
}

type note struct {
	Text string `json:"text"`
}

func TestCustomBlocksFromACatalogReadInEachRequest(t *testing.T) {
	notes := func(context.Context, *note) ([]form.Component, error) { return nil, nil }
	bound := mustBindIssue(t, func(i *issue) *form.Form {
		return form.New(form.NewRichEditor(&i.Slug).
			CustomBlock(form.NewCustomBlock("email", i18n.LabelOf("Email"), notes)).
			CustomBlock(form.NewCustomBlock("note", "Note", notes)))
	})
	blocks := func(components []schema.Component) []schema.RichEditorBlock {
		var blocks []schema.RichEditorBlock
		if err := json.Unmarshal(components[0].Props["customBlocks"], &blocks); err != nil {
			t.Fatal(err)
		}
		return blocks
	}
	if got, want := blocks(bound.Schema.Components), []schema.RichEditorBlock{{ID: "email", Label: "Email"}, {ID: "note", Label: "Note"}}; !slices.Equal(got, want) {
		t.Errorf("the custom blocks at boot are %+v, not %+v", got, want)
	}
	adjusted, err := bind.Adjust(channels.In(t, "vi"), bound.Adjustments, bound.Schema)
	if err != nil {
		t.Fatal(err)
	}
	if got, want := blocks(adjusted.Components), []schema.RichEditorBlock{{ID: "email", Label: "Thư điện tử"}, {ID: "note", Label: "Note"}}; !slices.Equal(got, want) {
		t.Errorf("the custom blocks in vi are %+v, not %+v", got, want)
	}
}

func TestAnOptionGroupsHeadingAndEnumOptionsFromACatalogReadInEachRequest(t *testing.T) {
	bound := mustBindIssue(t, func(i *issue) *form.Form {
		return form.New(
			form.NewSelect(&i.Status).OptionGroups(
				form.NewOptionGroup("Email").EnumOptions(channelEmail),
				form.NewOptionGroup("Phone", form.Option("call", "Call")).EnumOptions(channelSMS),
			),
		)
	})
	headings := func(at bind.Form) []string {
		var groups []schema.OptionGroup
		if err := json.Unmarshal(at.Schema.Components[0].Props["optionGroups"], &groups); err != nil {
			t.Fatal(err)
		}
		var words []string
		for _, group := range groups {
			words = append(words, group.Label+":")
			for _, option := range group.Options {
				words = append(words, option.Label)
			}
		}
		return words
	}
	if got := headings(bound); !slices.Equal(got, []string{"Email:", "Email", "Phone:", "Call", "Text message"}) {
		t.Errorf("the groups at boot are %q", got)
	}
	adjusted, err := bind.Adjust(channels.In(t, "vi"), bound.Adjustments, bound.Schema)
	if err != nil {
		t.Fatal(err)
	}
	vi := bound
	vi.Schema = adjusted
	if got := headings(vi); !slices.Equal(got, []string{"Thư điện tử:", "Thư điện tử", "Phone:", "Call", "Tin nhắn"}) {
		t.Errorf("the groups in vi are %q", got)
	}
}

func TestAChoiceTakesNoBlankTextAndAnEmptyOneChoosesNothing(t *testing.T) {
	a, none := form.Option("a", "A"), form.Option("", "None")
	for name, test := range map[string]struct {
		field func(i *issue) *form.Form
		// What a null and an empty text make of the column, or nothing where they fail.
		nothing, empty string
	}{
		"a select": {func(i *issue) *form.Form { return form.New(form.NewSelect(&i.Keywords).Options(a)) }, "null", "null"},
		"a radio":  {func(i *issue) *form.Form { return form.New(form.NewRadio(&i.Keywords).Options(a)) }, "null", "null"},
		"toggle buttons": {
			func(i *issue) *form.Form { return form.New(form.NewToggleButtons(&i.Keywords).Options(a)) }, "null", "null",
		},
		"a select of codes": {
			func(i *issue) *form.Form { return form.New(form.NewLanguageSelect(&i.Keywords)) }, "null", "null",
		},
		"an icon picker": {
			func(i *issue) *form.Form { return form.New(form.NewIconPicker(&i.Keywords)) }, "null", "null",
		},
		"an option for none": {
			func(i *issue) *form.Form { return form.New(form.NewSelect(&i.Keywords).Options(none, a)) }, "null", `""`,
		},
		"a column that isn't nullable": {
			func(i *issue) *form.Form { return form.New(form.NewSelect(&i.Status).Options(a)) }, "", "",
		},
		"a yes or no that isn't nullable": {
			func(i *issue) *form.Form { return form.New(form.NewSelect(&i.TrackOpens).Boolean()) }, "", "",
		},
		"an option for none on a column that isn't nullable": {
			func(i *issue) *form.Form { return form.New(form.NewSelect(&i.Status).Options(none, a)) }, `""`, `""`,
		},
	} {
		inputs := mustBindIssue(t, test.field).Inputs
		column := inputs[0].Field.Column
		for _, operation := range []schema.Operation{schema.OperationCreate, schema.OperationEdit} {
			for sent, want := range map[string]string{"null": test.nothing, `""`: test.empty, `"  "`: "", "": ""} {
				submitted := validate.Form{Inputs: inputs, Operation: operation, Values: map[string]jsontext.Value{}, Whole: true}
				if sent != "" {
					submitted.Values[column] = jsontext.Value(sent)
				}
				checked, err := validate.Check(t.Context(), submitted)
				// The column's own default, or the boot's check, gives a create that leaves it out a value.
				if sent == "" {
					if err != nil || operation == schema.OperationEdit && len(checked.Written) > 0 {
						t.Errorf("%s writes %v of a write that leaves it out on %s, with %v", name, checked.Written, operation, err)
					}
					continue
				}
				if want == "" {
					if err == nil {
						t.Errorf("%s takes %q on %s", name, sent, operation)
					}
					continue
				}
				if err != nil {
					t.Errorf("%s refuses %q on %s: %v", name, sent, operation, err)
					continue
				}
				if written, err := json.Marshal(checked.Wire.Elem().Field(0).Interface()); err != nil || string(written) != want {
					t.Errorf("%s makes %s of %q on %s, want %s, with %v", name, written, sent, operation, want, err)
				}
			}
		}
	}
}
