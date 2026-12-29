package react_test

import (
	"testing"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/halogentest/conformance"
	"halogenhq.dev/halogen/react"
)

func TestTheRendererConforms(t *testing.T) {
	halogentest.AssertRendererConforms(t, react.New())
}

func TestTheBundleIsServed(t *testing.T) {
	conformance.AssertBundleServed(t, react.New())
}
