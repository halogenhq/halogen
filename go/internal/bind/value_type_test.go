package bind

import (
	"reflect"
	"testing"

	"go.laravel.com/db"
)

func TestAColumnsValueIsReadWithoutItsPointerAndItsJSON(t *testing.T) {
	for _, test := range []struct {
		column, value reflect.Type
		list          bool
	}{
		{reflect.TypeFor[string](), reflect.TypeFor[string](), false},
		{reflect.TypeFor[*int64](), reflect.TypeFor[int64](), false},
		{reflect.TypeFor[[]string](), reflect.TypeFor[[]string](), true},
		{reflect.TypeFor[db.JSON[[]string]](), reflect.TypeFor[[]string](), true},
		{reflect.TypeFor[*db.JSON[map[string]string]](), reflect.TypeFor[map[string]string](), false},
	} {
		if got := ValueType(test.column); got != test.value {
			t.Errorf("ValueType(%s) = %s, want %s", test.column, got, test.value)
		}
		if got := IsList(test.column); got != test.list {
			t.Errorf("IsList(%s) = %t, want %t", test.column, got, test.list)
		}
	}
}
