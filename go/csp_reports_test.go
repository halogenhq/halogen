package halogen_test

import (
	"context"
	"net/http"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
)

func TestAPolicyRolledOutReportOnlySendsItsReportsToThePanel(t *testing.T) {
	renderer := halogentest.NewFixtureRenderer()
	panel := halogen.NewPanel("admin", func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }).Renderer(renderer).
		ContentSecurityPolicy(func(csp *halogen.ContentSecurityPolicy) *halogen.ContentSecurityPolicy {
			return csp.ReportToPanel().ReportOnly()
		})
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel, renderer}})

	login := client.Client.NewBrowser().Get("/admin/login").AssertOK().AssertHeaderMissing("Content-Security-Policy")
	policy := login.Header.Get("Content-Security-Policy-Report-Only")
	if !strings.Contains(policy, "; report-uri http://example.com/admin/csp-reports; report-to halogen-csp") {
		t.Errorf("the policy is %s", policy)
	}
	login.AssertHeader("Reporting-Endpoints", `halogen-csp="http://example.com/admin/csp-reports"`)

	// A browser sends its reports with neither the page's cookies nor its
	// CSRF token.
	report := []map[string]any{{"type": "csp-violation", "body": map[string]any{"effectiveDirective": "img-src", "blockedURL": "https://tracker.example/pixel.gif"}}}
	client.Client.NewBrowser().PostJSON("/admin/csp-reports", report).AssertStatus(http.StatusNoContent)
	client.Client.NewBrowser().PostJSON("/admin/csp-reports", map[string]any{"report": "none"}).AssertStatus(http.StatusBadRequest)
}
