package form_test

import (
	"context"
	"encoding/json/v2"
	"testing"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/internal/bind"
)

type product struct {
	ID          int64   `json:"id"`
	Name        string  `json:"name"`
	Description *string `json:"description"`
	CreatedAt   string  `json:"created_at"`
}

func TestATextInputSendsItsColumnAndWhatItSets(t *testing.T) {
	probe, p := bind.NewProbe[product]()
	bound, err := form.New(
		form.NewTextInput(&p.Name).Required().MaxLength(120).Placeholder("Linen Apron").HelperText("Shown in the shop."),
		form.NewTextInput(&p.Description).HiddenOn(halogen.OperationCreate),
		form.NewTextInput(&p.CreatedAt).Disabled(),
	).BindForm(probe)
	if err != nil {
		t.Fatal(err)
	}

	got, err := json.Marshal(bound.Schema)
	if err != nil {
		t.Fatal(err)
	}
	want := `{"columns":{"default":1,"md":2},"components":[` +
		`{"component":"TextInput","helperText":"Shown in the shop.","label":"Name","maxLength":120,"name":"name","placeholder":"Linen Apron","required":true},` +
		`{"component":"TextInput","hiddenOn":["create"],"label":"Description","name":"description","nullable":true,"required":false},` +
		`{"component":"TextInput","disabled":true,"label":"Created at","name":"created_at","required":false}]}`
	if !equalJSON(t, got, want) {
		t.Errorf("the form is\n%s\nnot\n%s", got, want)
	}
}

func TestAFieldThatIsHiddenOrDisabledIsNeverWritten(t *testing.T) {
	probe, p := bind.NewProbe[product]()
	bound, err := form.New(
		form.NewTextInput(&p.Name).RequiredOn(halogen.OperationCreate),
		form.NewTextInput(&p.Description).HiddenOn(halogen.OperationCreate),
		form.NewTextInput(&p.CreatedAt).Disabled(),
	).BindForm(probe)
	if err != nil {
		t.Fatal(err)
	}

	name, description, createdAt := bound.Inputs[0], bound.Inputs[1], bound.Inputs[2]
	if !name.Writes(halogen.OperationCreate) || !name.Writes(halogen.OperationEdit) {
		t.Error("the name isn't written on both pages")
	}
	if len(name.RulesOn(halogen.OperationCreate, false)) != 1 || len(name.RulesOn(halogen.OperationEdit, false)) != 0 {
		t.Error("the name isn't required on the create page alone")
	}
	if description.Writes(halogen.OperationCreate) || !description.Writes(halogen.OperationEdit) {
		t.Error("the description is written where it's hidden")
	}
	if createdAt.Writes(halogen.OperationCreate) || createdAt.Writes(halogen.OperationEdit) {
		t.Error("a disabled field is written")
	}
}

func TestAFormRefusesTwoFieldsThatWriteOneColumnOnOnePage(t *testing.T) {
	probe, p := bind.NewProbe[product]()
	_, err := form.New(form.NewTextInput(&p.Name), form.NewTextInput(&p.Name).Label("Title").HiddenOn(halogen.OperationCreate)).BindForm(probe)
	if err == nil || err.Error() != "the form has two fields that write product's name column on one page: keep one, or hide one there" {
		t.Errorf("the error is %v", err)
	}

	bound, err := form.New(
		form.NewHidden(&p.Name).FillOnCreateFunc(func(context.Context) (string, error) { return "Linen Apron", nil }),
		form.NewTextInput(&p.Name).HiddenOn(halogen.OperationCreate).ReadOnly(),
		form.NewTextInput(&p.Description).HiddenOn(halogen.OperationEdit),
		form.NewTextInput(&p.Description).HiddenOn(halogen.OperationCreate),
	).BindForm(probe)
	if err != nil {
		t.Fatal(err)
	}
	if len(bound.Inputs) != 4 || len(bound.Schema.Components) != 3 {
		t.Errorf("the form binds %d fields and shows %d, not 4 and 3, leaving out the one filled on create", len(bound.Inputs), len(bound.Schema.Components))
	}
}

func equalJSON(t *testing.T, got []byte, want string) bool {
	t.Helper()
	var a, b any
	if err := json.Unmarshal(got, &a); err != nil {
		t.Fatal(err)
	}
	if err := json.Unmarshal([]byte(want), &b); err != nil {
		t.Fatal(err)
	}
	x, _ := json.Marshal(a, json.Deterministic(true))
	y, _ := json.Marshal(b, json.Deterministic(true))

	return string(x) == string(y)
}
