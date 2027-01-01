package form_test

import (
	"context"
	"encoding/json/v2"
	"reflect"
	"slices"
	"strings"
	"testing"
	"time"

	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/richcontent"
	"halogenhq.dev/halogen/schema"
)

type author struct {
	ID   int64  `json:"id"`
	Name string `json:"name"`
}

type story struct {
	ID          int64      `json:"id"`
	Title       string     `json:"title"`
	Status      string     `json:"status"`
	Published   bool       `json:"published"`
	PublishedAt *time.Time `json:"published_at"`
	EmbargoOn   date.Date  `json:"embargo_on"`
	Words       int        `json:"words"`
	AuthorID    int64      `json:"author_id"`
	Author      *author    `json:"author,omitzero" model:"belongs_to"`
	Editors     []author   `json:"editors,omitzero" model:"belongs_to_many"`
}

func bindForm[M any](t *testing.T, build func(m *M) *form.Form) (bind.Form, error) {
	t.Helper()
	probe, m := bind.NewProbe[M]()

	return build(m).BindForm(probe)
}

func TestANumberThatIsntAPointerIsRequiredUnlessTheFormGivesItADefault(t *testing.T) {
	for want, build := range map[string]func(s *story) *form.TextInput{
		`"required":true`:  func(s *story) *form.TextInput { return form.NewTextInput(&s.Words) },
		`"required":false`: func(s *story) *form.TextInput { return form.NewTextInput(&s.Words).Default(0) },
		`"required":false,"requiredOn":["create","view"]`: func(s *story) *form.TextInput {
			return form.NewTextInput(&s.Words).DisabledOn(schema.OperationEdit)
		},
	} {
		bound, err := bindForm(t, func(s *story) *form.Form { return form.New(build(s)) })
		if err != nil {
			t.Fatal(err)
		}
		got, err := json.Marshal(bound.Schema.Components[0], json.Deterministic(true))
		if err != nil {
			t.Fatal(err)
		}
		if !strings.Contains(string(got), want) {
			t.Errorf("the input is %s, without %s", got, want)
		}
	}
	empty := errorsOf(t, func(s *story) *form.Form { return form.New(form.NewTextInput(&s.Words)) }, `{"words":null}`)
	if !slices.Equal(empty["words"], []string{"The words field is required."}) {
		t.Errorf("an empty word count answers %v", empty)
	}
}

func TestAToggleAndAnIntegerInputSendWhatTheirColumnsGive(t *testing.T) {
	bound, err := bindForm(t, func(s *story) *form.Form {
		return form.New(form.NewToggle(&s.Published), form.NewTextInput(&s.Words).MinValue(0))
	})
	if err != nil {
		t.Fatal(err)
	}
	got, err := json.Marshal(bound.Schema.Components)
	if err != nil {
		t.Fatal(err)
	}
	want := `[{"component":"Toggle","default":false,"label":"Published","name":"published","required":false},` +
		`{"component":"TextInput","inputMode":"numeric","label":"Words","minValue":0,"name":"words","required":true,"type":"number"}]`
	if !equalJSON(t, got, want) {
		t.Errorf("the fields are\n%s\nnot\n%s", got, want)
	}
	if len(bound.Inputs[1].Rules) != 2 {
		t.Errorf("the integer input has %d rules, not its integer and minimum rules", len(bound.Inputs[1].Rules))
	}
}

func TestASelectOfABelongsToRelationshipLoadsItsOptionsFromTheServer(t *testing.T) {
	bound, err := bindForm(t, func(s *story) *form.Form {
		return form.New(form.NewSelect(&s.AuthorID).Relationship(&s.Author, &s.Author.Name).Preload())
	})
	if err != nil {
		t.Fatal(err)
	}
	got, err := json.Marshal(bound.Schema.Components[0])
	if err != nil {
		t.Fatal(err)
	}
	want := `{"component":"Select","label":"Author id","name":"author_id","relationship":{"preload":true,"titleAttribute":"name"},"required":true}`
	if !equalJSON(t, got, want) {
		t.Errorf("the select is\n%s\nnot\n%s", got, want)
	}
	if bound.Inputs[0].Options == nil || bound.Inputs[0].OptionLabels == nil {
		t.Error("the select finds neither its options nor its chosen option's label")
	}
}

type member struct{}

func TestARelationshipSelectNarrowsSearchesAndLabelsItsOptions(t *testing.T) {
	bound, err := bindForm(t, func(s *story) *form.Form {
		return form.New(
			form.NewSelect(&s.AuthorID).Relationship(&s.Author, &s.Author.Name).
				QueryFunc(func(_ context.Context, query *model.Builder[author], _ *member) (*model.Builder[author], error) {
					return query, nil
				}).
				SearchableColumns(func(a *author) []any { return []any{&a.Name, &a.ID} }).
				OptionLabelFunc(func(_ context.Context, a *author) string { return strings.ToUpper(a.Name) }).
				OptionsLimit(5),
			form.NewBelongsToManySelect(&s.Editors, func(a *author) *string { return &a.Name }).
				QueryFunc(func(_ context.Context, query *model.Builder[author], _ *member) (*model.Builder[author], error) {
					return query, nil
				}),
		)
	})
	if err != nil {
		t.Fatal(err)
	}
	for _, input := range bound.Inputs {
		if input.NarrowsFor != reflect.TypeFor[member]() || input.Holds == nil {
			t.Errorf("the %s select narrows for %v", input.Field.Column, input.NarrowsFor)
		}
	}
}

func TestARelationshipSelectRefusesSettingsItCantApply(t *testing.T) {
	tests := map[string]struct {
		build func(s *story) *form.Form
		want  string
	}{
		"a search of no column": {
			func(s *story) *form.Form {
				return form.New(form.NewSelect(&s.AuthorID).Relationship(&s.Author, &s.Author.Name).SearchableColumns(func(*author) []any { return []any{new(string)} }))
			},
			"the select's SearchableColumns: ",
		},
		"no option at a time": {
			func(s *story) *form.Form {
				return form.New(form.NewSelect(&s.AuthorID).Relationship(&s.Author, &s.Author.Name).OptionsLimit(0))
			},
			"loads one at least",
		},
		"no related record in a checkbox list": {
			func(s *story) *form.Form {
				return form.New(form.NewBelongsToManyCheckboxList(&s.Editors, func(a *author) *string { return &a.Name }).OptionsLimit(0))
			},
			"a checkbox list shows 0 related records: it shows one at least",
		},
		"a limit of a checkbox list's own options": {
			func(s *story) *form.Form {
				return form.New(form.NewCheckboxList(&s.Status).Options(form.Option("draft", "Draft")).OptionsLimit(5))
			},
			"calls OptionsLimit, which counts a relationship's records",
		},
		"a query of another model": {
			func(s *story) *form.Form {
				return form.New(form.NewSelect(&s.AuthorID).Relationship(&s.Author, &s.Author.Name).
					Scope(func(query *model.Builder[story]) *model.Builder[story] { return query }))
			},
			"narrows a query of form_test.story",
		},
		"labels of another model": {
			func(s *story) *form.Form {
				return form.New(form.NewSelect(&s.AuthorID).Relationship(&s.Author, &s.Author.Name).
					OptionLabelFunc(func(_ context.Context, s *story) string { return s.Title }))
			},
			"form_test.story",
		},
		"no relationship": {
			func(s *story) *form.Form {
				return form.New(form.NewSelect(&s.Status).Options(form.Option("draft", "Draft")).SearchableColumns(func(s *story) []any { return []any{&s.Status} }))
			},
			"has no relationship",
		},
	}
	for name, test := range tests {
		t.Run(name, func(t *testing.T) {
			_, err := bindForm(t, test.build)
			if err == nil || !strings.Contains(err.Error(), test.want) {
				t.Errorf("the error is %v, not one that says %q", err, test.want)
			}
		})
	}
}

func TestABelongsToManySelectPreloadsItsOptions(t *testing.T) {
	bound, err := bindForm(t, func(s *story) *form.Form {
		return form.New(form.NewBelongsToManySelect(&s.Editors, func(a *author) *string { return &a.Name }).Preload())
	})
	if err != nil {
		t.Fatal(err)
	}
	relationship, err := json.Marshal(component(t, bound, 0)["relationship"])
	if err != nil {
		t.Fatal(err)
	}
	if want := `{"preload":true,"titleAttribute":"name"}`; !equalJSON(t, relationship, want) {
		t.Errorf("the select's relationship is %s, not %s", relationship, want)
	}
}

func TestASelectRefusesARelationshipThatIsntItsColumns(t *testing.T) {
	tests := map[string]struct {
		build func(s *story) *form.Form
		want  string
	}{
		"a pointer outside the probe": {
			func(s *story) *form.Form {
				elsewhere := &story{Author: &author{}}
				return form.New(form.NewSelect(&s.AuthorID).Relationship(&elsewhere.Author, &elsewhere.Author.Name))
			},
			"isn't a relationship of story",
		},
		"another column than the foreign key": {
			func(s *story) *form.Form {
				return form.New(form.NewSelect(&s.Words).Relationship(&s.Author, &s.Author.Name))
			},
			"the author relationship's foreign key is author_id, not the select's words column",
		},
		"a title that isn't a column": {
			func(s *story) *form.Form {
				return form.New(form.NewSelect(&s.AuthorID).Relationship(&s.Author, &s.Status))
			},
			"isn't a column of author",
		},
		"no source of options": {
			func(s *story) *form.Form { return form.New(form.NewSelect(&s.Status)) },
			"needs one source of options",
		},
		"a multiple select of one value": {
			func(s *story) *form.Form {
				return form.New(form.NewSelect(&s.Status).Options(form.Option("draft", "Draft")).Multiple())
			},
			"chooses several options",
		},
	}
	for name, test := range tests {
		t.Run(name, func(t *testing.T) {
			_, err := bindForm(t, test.build)
			if err == nil || !strings.Contains(err.Error(), test.want) {
				t.Errorf("the error is %v, not one that says %q", err, test.want)
			}
		})
	}
}

func TestAPickerOfADateTakesNoTimeZone(t *testing.T) {
	_, err := bindForm(t, func(s *story) *form.Form {
		return form.New(form.NewDateTimePicker(&s.EmbargoOn).Timezone("Europe/Paris"))
	})
	if err == nil || !strings.Contains(err.Error(), "which no time zone shifts") {
		t.Errorf("the error is %v", err)
	}
}

func TestAHiddenFieldFilledOnCreateIsNeverWrittenFromTheRequest(t *testing.T) {
	bound, err := bindForm(t, func(s *story) *form.Form {
		return form.New(form.NewHidden(&s.AuthorID).FillOnCreateFunc(func(context.Context) (int64, error) { return 3, nil }))
	})
	if err != nil {
		t.Fatal(err)
	}
	input := bound.Inputs[0]
	if input.Writes(schema.OperationCreate) || input.FillOnCreate == nil {
		t.Error("the hidden field takes the request's value")
	}
	value, err := input.FillOnCreate(t.Context())
	if err != nil || value != int64(3) {
		t.Errorf("the field fills %v, %v", value, err)
	}

	_, err = bindForm(t, func(s *story) *form.Form {
		return form.New(form.NewHidden(&s.AuthorID).FillOnCreateFunc(func(context.Context) (string, error) { return "3", nil }))
	})
	if err == nil || !strings.Contains(err.Error(), "fills its column, of type int64, with a value of type string") {
		t.Errorf("the error is %v", err)
	}
}

func TestExpressionsFlattenTheirOperandsAndUnwrapADoubleNot(t *testing.T) {
	bound, err := bindForm(t, func(s *story) *form.Form {
		published := form.Field(&s.Published).IsTrue()
		return form.New(
			form.NewTextInput(&s.Title).VisibleWhen(published.And(form.Field(&s.Words).GT(10)).And(form.Field(&s.Status).Eq("draft"))),
			form.NewTextInput(&s.Status).HiddenWhen(form.Field(&s.PublishedAt).Blank().Not()),
		)
	})
	if err != nil {
		t.Fatal(err)
	}
	title, status := bound.Inputs[0].Conditions, bound.Inputs[1].Conditions
	if title.VisibleWhen.Op != schema.ExprOpAnd || len(title.VisibleWhen.Exprs) != 3 {
		t.Errorf("the conjunction is %+v", title.VisibleWhen)
	}
	if status.HiddenWhen.Op != schema.ExprOpFilled {
		t.Errorf("not not filled is %+v", status.HiddenWhen)
	}
}

func TestATemplateTakesABraceForEachOfItsFields(t *testing.T) {
	for template, want := range map[string]string{
		"{} and {} and {}": "more {} than fields",
		"{}":               "a {} for each of its fields",
		"{ } {}":           "a lone",
	} {
		_, err := bindForm(t, func(s *story) *form.Form {
			return form.New(form.NewTextInput(&s.Title).DeriveFromTemplate(template, &s.Status, &s.Title))
		})
		if err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("the template %q fails with %v, not one that says %q", template, err, want)
		}
	}
}

func TestADefaultFuncIsAValueOfItsColumnAndTheOnlyDefault(t *testing.T) {
	bound, err := bindForm(t, func(s *story) *form.Form {
		return form.New(form.NewTextInput(&s.Words).DefaultFunc(func(context.Context) (int, error) { return 250, nil }))
	})
	if err != nil {
		t.Fatal(err)
	}
	if value, err := bound.Inputs[0].DefaultFunc(t.Context()); err != nil || string(value) != "250" {
		t.Errorf("the default is %s, %v", value, err)
	}
	for _, build := range []func(s *story) *form.Form{
		func(s *story) *form.Form {
			return form.New(form.NewTextInput(&s.Words).DefaultFunc(func(context.Context) (string, error) { return "many", nil }))
		},
		func(s *story) *form.Form {
			return form.New(form.NewTextInput(&s.Words).Default(1).DefaultFunc(func(context.Context) (int, error) { return 2, nil }))
		},
	} {
		if _, err := bindForm(t, build); err == nil {
			t.Error("a default that isn't the column's, or a second one, binds")
		}
	}
}

type credit struct {
	Name string `json:"name"`
}

// Its lists start empty unless a default fills them.
type lineup struct {
	ID      int64             `json:"id"`
	Credits db.JSON[[]credit] `json:"credits"`
	Photos  []string          `json:"photos"`
	Topics  []string          `json:"topics"`
}

func TestAListsDefaultFuncReplacesItsEmptyDefault(t *testing.T) {
	credits := func(context.Context) (db.JSON[[]credit], error) {
		return db.JSON[[]credit]{V: []credit{{Name: "Editor"}}}, nil
	}
	none := func(context.Context) ([]string, error) { return []string{"rust"}, nil }
	probe, l := bind.NewProbe[lineup]()
	bound, err := form.New(
		form.NewRepeater(&l.Credits).Simple(func(c *credit) form.Component { return form.NewTextInput(&c.Name) }).DefaultFunc(credits),
		form.NewFileUpload(&l.Photos).DefaultFunc(none),
		form.NewTagsInput(&l.Topics).DefaultFunc(none),
	).BindForm(probe)
	if err != nil {
		t.Fatal(err)
	}
	for _, input := range bound.Inputs {
		if input.DefaultFunc == nil {
			t.Errorf("the %s field lost its DefaultFunc", input.Field.Column)
		}
	}
}

func TestAFormRefusesExpressionsThatHideOrDisableTheirFieldsInACycle(t *testing.T) {
	for want, build := range map[string]func(s *story) *form.Form{
		"(title → title)": func(s *story) *form.Form {
			return form.New(form.NewTextInput(&s.Title).DisabledWhen(form.Field(&s.Title).Filled()))
		},
		"(title → status → words → title)": func(s *story) *form.Form {
			return form.New(
				form.NewToggle(&s.Published),
				form.NewTextInput(&s.Title).HiddenWhen(form.Field(&s.Published).IsTrue().And(form.Field(&s.Status).Filled())),
				form.NewTextInput(&s.Words).VisibleWhen(form.Field(&s.Title).Filled()),
				form.NewTextInput(&s.Status).DisabledWhen(form.Field(&s.Words).Eq(0).Not()),
			)
		},
		// The author isn't a field, so only the words it compares with close
		// the cycle.
		"(words → author_id → words)": func(s *story) *form.Form {
			return form.New(
				form.NewTextInput(&s.Words).HiddenWhen(form.Field(&s.ID).GTField(form.Field(&s.AuthorID))),
				form.NewTextInput(&s.AuthorID).DisabledWhen(form.Field(&s.ID).LTEField(form.Field(&s.Words))),
			)
		},
	} {
		if _, err := bindForm(t, build); err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("the error doesn't say %s: %v", want, err)
		}
	}

	_, err := bindForm(t, func(s *story) *form.Form {
		return form.New(
			form.NewToggle(&s.Published).DisabledWhen(form.Field(&s.Title).Eq("locked")),
			form.NewDateTimePicker(&s.PublishedAt).VisibleWhen(form.Field(&s.Published).IsTrue()),
			form.NewTextInput(&s.Title).
				RequiredWhen(form.Field(&s.Title).Filled().Or(form.Field(&s.PublishedAt).Filled())).
				VisibleWhen(form.Field(&s.Status).Filled()),
		)
	})
	if err != nil {
		t.Errorf("RequiredWhen doesn't change a value, and a name that isn't a field reads as null: %v", err)
	}
}

func TestARichEditorLoadsItsExtensionsOnce(t *testing.T) {
	callouts := richcontent.Extension{Name: "callouts", Elements: map[string][]string{"aside": {"data-tone"}}}
	bound, err := bindForm(t, func(s *story) *form.Form {
		return form.New(form.NewRichEditor(&s.Title).Extension(callouts).Extension(callouts))
	})
	if err != nil {
		t.Fatal(err)
	}
	if got := string(bound.Schema.Components[0].Props["extensions"]); got != `["callouts"]` {
		t.Errorf("the editor loads %s", got)
	}
	if rules := bound.Inputs[0].Content.Rules; len(rules.Extensions) != 1 {
		t.Errorf("the content keeps the elements of %d extensions", len(rules.Extensions))
	}
	if _, err := bindForm(t, func(s *story) *form.Form {
		return form.New(form.NewRichEditor(&s.Title).Extension(richcontent.Extension{}))
	}); err == nil || !strings.Contains(err.Error(), "its extension has no name") {
		t.Errorf("an extension without a name fails with %v", err)
	}
}

func TestOneTimeCodeLengthAtBoot(t *testing.T) {
	for _, length := range []uint8{0, 1, 255} {
		_, err := bindForm(t, func(s *story) *form.Form {
			return form.New(form.NewOneTimeCodeInput(&s.Title).Length(length))
		})
		if (err == nil) != (length > 0) {
			t.Errorf("one-time code length %d returned %v", length, err)
		}
	}
}

func TestPickerBoundsAtBoot(t *testing.T) {
	for _, test := range []struct {
		day     time.Weekday
		minutes int
		valid   bool
	}{
		{time.Sunday, 1, true},
		{time.Saturday, 59, true},
		{-1, 1, false},
		{7, 1, false},
		{0, 0, false},
		{0, 60, false},
	} {
		_, err := bindForm(t, func(s *story) *form.Form {
			return form.New(form.NewDateTimePicker(&s.PublishedAt).FirstDayOfWeek(test.day).MinutesStep(test.minutes))
		})
		if (err == nil) != test.valid {
			t.Errorf("picker %+v returned %v", test, err)
		}
	}
}
