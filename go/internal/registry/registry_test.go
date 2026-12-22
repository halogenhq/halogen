package registry_test

import (
	"reflect"
	"strings"
	"testing"

	"go.laravel.com/broadcast"

	"halogenhq.dev/halogen/internal/registry"
)

type account[K any] struct{ _ K }

type người struct{}

func TestEachUserTypeHasANameThatAChannelTakes(t *testing.T) {
	staff, whole := registry.TypeNames(reflect.TypeFor[account[strings.Builder]]())
	other, otherWhole := registry.TypeNames(reflect.TypeFor[account[*strings.Reader]]())
	if staff != "account" || other != "account" || whole == otherWhole || !strings.HasPrefix(whole, "account-") {
		t.Errorf("two types of one name are %q, %q, %q and %q", staff, whole, other, otherWhole)
	}
	short, hash := registry.TypeNames(reflect.TypeFor[người]())
	if short != "" || len(hash) != 16 {
		t.Errorf("a type whose name isn't ASCII is %q and %q", short, hash)
	}
	for _, name := range []string{whole, otherWhole, hash} {
		if err := broadcast.Private("halogen-user." + name + ".7").Validate(); err != nil {
			t.Error(err)
		}
	}
}
