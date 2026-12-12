// Package csp_test checks the panels of the Go edition's page "Configure
// Content Security Policy" (docs/go/deployment/csp.md), which Shop doesn't
// register.
package csp_test

import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/docs/deployment/csp/admin"
	reports "shop/docs/deployment/csp/reports"
	rollout "shop/docs/deployment/csp/rollout"
)

func TestEachPanelBoots(t *testing.T) {
	halogentest.AssertPanelBoots(t, admin.Panel())
	halogentest.AssertPanelBoots(t, reports.Panel())
	halogentest.AssertPanelBoots(t, rollout.Panel())
}
