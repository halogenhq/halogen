package vue_test

import (
	"testing"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/halogentest/conformance"
	"halogenhq.dev/halogen/vue"
)

func TestTheRendererConforms(t *testing.T) {
	halogentest.AssertRendererConforms(t, vue.New())
}

func TestTheBundleIsServed(t *testing.T) {
	conformance.AssertBundleServed(t, vue.New())
}
