package form_test

import (
	"encoding/json/v2"
	"fmt"
	"os"
	"slices"
	"strings"
	"testing"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
)

func TestAPhoneInputWritesAndRefusesTheSharedCases(t *testing.T) {
	file, err := os.ReadFile("../../conformance/vectors/phone-numbers.json")
	if err != nil {
		t.Fatal(err)
	}
	var vector struct {
		Cases []struct {
			Name           string   `json:"name"`
			Text           string   `json:"text"`
			DefaultCountry string   `json:"defaultCountry"`
			Only           []string `json:"only"`
			Value          string   `json:"value"`
			Error          string   `json:"error"`
		} `json:"cases"`
	}
	if err := json.Unmarshal(file, &vector); err != nil {
		t.Fatal(err)
	}
	if len(vector.Cases) == 0 {
		t.Fatal("the vector has no case")
	}
	words := map[string]string{
		"validation.phone":           "The value field must be a valid phone number.",
		"validation.phone_country":   "The value field doesn't take phone numbers from this country.",
		"validation.phone_extension": "The value field must be a phone number without an extension.",
	}
	for _, test := range vector.Cases {
		input := mustBindIssue(t, func(i *issue) *form.Form {
			number := form.NewPhoneInput(&i.Status).DefaultCountry(test.DefaultCountry)
			if len(test.Only) > 0 {
				number.Only(test.Only[0], test.Only[1:]...)
			}
			return form.New(number)
		}).Inputs[0]
		value, _ := input.Clean(t.Context(), test.Text).(string)
		if value != test.Value {
			t.Errorf("%s: the input writes %q, not %q", test.Name, value, test.Value)
		}
		var want []string
		if test.Error != "" {
			want = []string{words[test.Error]}
		}
		if got := messages(t, input, value); !slices.Equal(got, want) {
			t.Errorf("%s: the input answers %v, not %v", test.Name, got, want)
		}
	}
}

func TestAPhoneInputRefusesCountriesItCannotRead(t *testing.T) {
	for want, build := range map[string]func(i *issue) *form.PhoneInput{
		`the status phone input offers "vn", which isn't the ISO 3166-1 alpha-2 code`: func(i *issue) *form.PhoneInput {
			return form.NewPhoneInput(&i.Status).Only("VN", "vn")
		},
		`the status phone input defaults to "001", which isn't`: func(i *issue) *form.PhoneInput {
			return form.NewPhoneInput(&i.Status).DefaultCountry("001")
		},
		`the status phone input defaults to "US", which Only leaves out`: func(i *issue) *form.PhoneInput {
			return form.NewPhoneInput(&i.Status).DefaultCountry("US").Only("VN")
		},
		"can't hold: use a string column": func(i *issue) *form.PhoneInput {
			return form.NewPhoneInput(&i.LaunchAt)
		},
	} {
		if _, err := bindIssue(t, func(i *issue) *form.Form { return form.New(build(i)) }); err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("the error is %v, not %q", err, want)
		}
	}
}

func TestAPhoneInputSendsWhatDiffersFromItsDefaults(t *testing.T) {
	bound := mustBindIssue(t, func(i *issue) *form.Form {
		return form.New(
			form.NewPhoneInput(&i.Status).Format(schema.PhoneFormatInternational).Autocomplete(schema.AutocompleteTel),
			form.NewPhoneInput(&i.Keywords).Only("VN", "SG", "VN").Format(schema.PhoneFormatNational).Autocomplete(schema.AutocompleteOff),
		)
	})
	plain, local := component(t, bound, 0), component(t, bound, 1)
	for _, prop := range []string{"format", "autocomplete", "defaultCountry", "countries", "nullable"} {
		if value, ok := plain[prop]; ok {
			t.Errorf("the plain input sends %s, %v", prop, value)
		}
	}
	if got := fmt.Sprint(local["countries"]); got != "[VN SG]" {
		t.Errorf("the local input takes the numbers of %s", got)
	}
	if local["format"] != "national" || local["autocomplete"] != "off" || local["nullable"] != true {
		t.Errorf("the local input sends %v", local)
	}
	if got := bound.Inputs[1].Clean(t.Context(), "  "); got != nil {
		t.Errorf("an empty number of a nullable column is %v", got)
	}
}
