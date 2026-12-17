package conformance_test

import (
	"fmt"
	"testing"

	"halogenhq.dev/halogen/halogentest/conformance"
)

// A case is named by its path, and acts as one of the seed's personas.
func ExampleReadHTTPCases() {
	t := new(testing.T) // the test's
	cases := conformance.ReadHTTPCases(t, "../../../conformance/http")

	fmt.Println(cases.Case(t, "smoke/orders").Persona())
	// Output: admin
}
