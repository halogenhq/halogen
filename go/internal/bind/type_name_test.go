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

type (
	HealthPage[U any]    struct{}
	RetryJob[U, R any]   struct{}
	APIKeyAction         struct{}
	healthCheckUser      struct{}
	failedJob[K ~string] struct{}
)

// A role holds the name, so a change in how reflect writes a generic type's name must fail here rather than rename it.
func TestAnAuthorizeGoesByItsTypesNameWithoutTypeArguments(t *testing.T) {
	for declared, want := range map[any]string{
		HealthPage[healthCheckUser]{}:                               "HealthPage::authorize",
		&HealthPage[schema.Resource]{}:                              "HealthPage::authorize",
		RetryJob[healthCheckUser, map[string][]failedJob[string]]{}: "RetryJob::authorize",
		APIKeyAction{}: "ApiKeyAction::authorize",
	} {
		if got := AuthorizeName(TypeOf(declared)); got != want {
			t.Errorf("%T authorizes as %q, not %q", declared, got, want)
		}
	}
}
