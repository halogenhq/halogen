package form_test

import (
	"encoding/json/v2"
	"errors"
	"net/http/httptest"
	"net/netip"
	"reflect"
	"slices"
	"strings"
	"testing"
	"uuid"

	"go.laravel.com/crypt"
	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/validate"
)

// vault keeps a secret encrypted.
type vault struct {
	ID     int64                    `json:"id"`
	Secret *crypt.Encrypted[string] `json:"-"`
}

// device is a model of the column types that a text input edits beside
// text and the signed integers.
type device struct {
	ID       int64       `json:"id"`
	Serial   uint64      `json:"serial"`
	Slot     int8        `json:"slot"`
	Token    uuid.UUID   `json:"token"`
	Address  *netip.Addr `json:"address"`
	Hostname string      `json:"hostname"`
}

// validated validates body against the create rules of the device form that
// build returns, and returns the device that it binds and the messages by
// field.
func validated(t *testing.T, build func(d *device) *form.Form, body string) (*device, map[string][]string) {
	t.Helper()
	probe, d := bind.NewProbe[device]()
	bound, err := build(d).BindForm(probe)
	if err != nil {
		t.Fatal(err)
	}
	wire := validate.Wire(bound.Inputs, halogen.OperationCreate)
	var rules []validation.FieldRules
	for i, input := range bound.Inputs {
		rules = append(rules, fieldRules{field: wire.Elem().Field(i).Addr().Interface(), rules: input.RulesOn(halogen.OperationCreate, false), label: input.Attribute})
	}
	request := httptest.NewRequest("POST", "/devices", strings.NewReader(body))
	request.Header.Set("Content-Type", "application/json")
	err = web.NewRequest(request).ValidateInto(wire.Interface(), rules...)
	messages := map[string][]string{}
	if invalid, ok := errors.AsType[*web.InputError](err); ok {
		for field, list := range invalid.Fields.All() {
			messages[field] = list
		}
		return nil, messages
	} else if err != nil {
		t.Fatal(err)
	}
	saved := new(device)
	for i, input := range bound.Inputs {
		column := reflect.ValueOf(saved).Elem().FieldByIndex(input.Field.Index)
		if input.Dehydrate == nil {
			column.Set(wire.Elem().Field(i))
		} else if err := input.Dehydrate(wire.Elem().Field(i), column); err != nil {
			t.Fatal(err)
		}
	}

	return saved, messages
}

func TestATextInputReadsBackAnIntegerThatTheBrowserHoldsAsText(t *testing.T) {
	build := func(d *device) *form.Form {
		return form.New(form.NewTextInput(&d.Serial), form.NewTextInput(&d.Slot))
	}
	saved, failed := validated(t, build, `{"serial":"18446744073709551615","slot":-5}`)
	if len(failed) != 0 || saved.Serial != 18446744073709551615 || saved.Slot != -5 {
		t.Errorf("the device is %+v, with the errors %v", saved, failed)
	}
	if _, failed := validated(t, build, `{"serial":-1,"slot":200}`); len(failed["serial"]) == 0 || len(failed["slot"]) == 0 {
		t.Errorf("a negative serial and a slot past an int8 answer %v", failed)
	}
}

func TestATextInputOfAUUIDOrAnAddressRequiresOne(t *testing.T) {
	build := func(d *device) *form.Form {
		return form.New(form.NewTextInput(&d.Token), form.NewTextInput(&d.Address))
	}
	saved, failed := validated(t, build, `{"token":"7c9e6679-7425-40de-944b-e07fc1f90ae7","address":"2001:db8::1"}`)
	if len(failed) != 0 || saved.Token != uuid.MustParse("7c9e6679-7425-40de-944b-e07fc1f90ae7") || *saved.Address != netip.MustParseAddr("2001:db8::1") {
		t.Errorf("the device is %+v, with the errors %v", saved, failed)
	}
	_, failed = validated(t, build, `{"token":"7c9e6679","address":"192.168.1"}`)
	if !slices.Contains(failed["token"], "The token field must be a valid UUID.") || !slices.Contains(failed["address"], "The address field must be a valid IP address.") {
		t.Errorf("a short UUID and address answer %v", failed)
	}

	probe, d := bind.NewProbe[device]()
	bound, err := form.New(form.NewTextInput(&d.Token)).BindForm(probe)
	if err != nil {
		t.Fatal(err)
	}
	got, err := json.Marshal(bound.Schema.Components[0])
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(got), `"pattern":"^[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}$"`) {
		t.Errorf("the UUID's input is %s, without the browser's pattern", got)
	}
}

func TestATextInputRequiresTheKindOfAddressItAsksFor(t *testing.T) {
	for setter, want := range map[string]map[string]string{
		"IPv4": {"192.168.1.10": "", "2001:db8::1": "The hostname field must be a valid IPv4 address."},
		"IPv6": {"2001:db8::1": "", "192.168.1.10": "The hostname field must be a valid IPv6 address."},
		"IP":   {"192.168.1.10": "", "fe80::1%eth0": "The hostname field must be a valid IP address."},
	} {
		build := func(d *device) *form.Form {
			input := form.NewTextInput(&d.Hostname)
			switch setter {
			case "IPv4":
				input.IPv4()
			case "IPv6":
				input.IPv6()
			default:
				input.IP()
			}
			return form.New(input)
		}
		for address, message := range want {
			_, failed := validated(t, build, `{"hostname":"`+address+`"}`)
			if got := strings.Join(failed["hostname"], " "); got != message {
				t.Errorf("%s with %s answers %q, not %q", setter, address, got, message)
			}
		}
	}
}

func TestANumbersInputRefusesAnAddress(t *testing.T) {
	probe, d := bind.NewProbe[device]()
	_, err := form.New(form.NewTextInput(&d.Serial).IP()).BindForm(probe)
	if err == nil || !strings.Contains(err.Error(), "the serial field is a number, which Email, Password, Tel, URL, IP and UUID can't write") {
		t.Errorf("an address on a number's input fails with %v", err)
	}
}

func TestAFieldOfAnEncryptedColumnIsRefused(t *testing.T) {
	probe, v := bind.NewProbe[vault]()
	_, err := form.New(form.NewHidden(&v.Secret)).BindForm(probe)
	want := "vault's secret column is a crypt.Encrypted, which never leaves the server: show what it may tell with a computed column, such as table.NewComputedTextColumn, and write it from an action's input or a hook"
	if err == nil || !strings.Contains(err.Error(), want) {
		t.Errorf("a field of an encrypted column fails with %v", err)
	}
}
