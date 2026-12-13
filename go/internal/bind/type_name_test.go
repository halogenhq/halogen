package bind

import (
	"reflect"
	"testing"

	"halogenhq.dev/halogen/schema"
)

type checkLink[U any] struct{}

func TestATypesNameLeavesOutItsTypeArguments(t *testing.T) {
	for typ, want := range map[reflect.Type]string{
		reflect.TypeFor[checkLink[schema.Resource]](): "checkLink",
		reflect.TypeFor[Field]():                      "Field",
	} {
		if got := TypeName(typ); got != want {
			t.Errorf("%s is named %q, not %q", typ, got, want)
		}
	}
}
