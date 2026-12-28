package svelte_test

import (
	"testing"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/halogentest/conformance"
	"halogenhq.dev/halogen/svelte"
)

func TestTheRendererConforms(t *testing.T) {
	halogentest.AssertRendererConforms(t, svelte.New())
}

func TestTheBundleIsServed(t *testing.T) {
	conformance.AssertBundleServed(t, svelte.New())
}
