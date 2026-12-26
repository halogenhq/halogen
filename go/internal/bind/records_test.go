package bind

import (
	"reflect"
	"testing"
	"uuid"
)

func TestAKeyParsesAsTextAUUIDAsItsOwnTextAndANumberAsJSON(t *testing.T) {
	id := uuid.MustParse("0193f4c2-7b1e-7c3a-9d2e-5f6a7b8c9d0e")
	cases := []struct {
		text string
		of   reflect.Type
		want any
	}{
		{"draft", reflect.TypeFor[string](), "draft"},
		{id.String(), reflect.TypeFor[uuid.UUID](), id},
		{"42", reflect.TypeFor[int64](), int64(42)},
	}
	for _, c := range cases {
		got, err := ParseKey(c.text, c.of)
		if err != nil || got != c.want {
			t.Errorf("ParseKey(%q, %s) = %v, %v; want %v", c.text, c.of, got, err, c.want)
		}
	}
	if _, err := ParseKey("not a uuid", reflect.TypeFor[uuid.UUID]()); err == nil {
		t.Error("a text that isn't a UUID parsed as one")
	}
}

func TestTextsThatAreNoKeyAreLeftOut(t *testing.T) {
	if keys := ParsedKeys([]string{"draft", "7", "2.5", "99999999999999999999"}, reflect.TypeFor[int64]()); !reflect.DeepEqual(keys, []any{int64(7)}) {
		t.Errorf("the keys are %v", keys)
	}
	if keys := ParsedKeys([]string{"draft"}, reflect.TypeFor[uuid.UUID]()); keys != nil {
		t.Errorf("the keys are %v", keys)
	}
}
