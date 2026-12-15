package halogen

import (
	"context"
	"strings"
	"testing"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/internal/csp"
)

func TestAPolicyThatWouldLetScriptsRunStopsTheBoot(t *testing.T) {
	panel := NewPanel("admin", func() auth.Ability[storyUser] { return func(context.Context, *storyUser) error { return nil } }).
		ContentSecurityPolicy(func(csp *ContentSecurityPolicy) *ContentSecurityPolicy {
			return csp.Add(DirectiveScriptSrc, "'unsafe-eval'", "*").
				Add(DirectiveStyleSrc, "'UNSAFE-INLINE'").
				Add(DirectiveImgSrc, "https://a.example.com https://b.example.com", "", "https://c.example.com;").
				Add(Directive("default-src"), "https:")
		})

	message := panel.Check().Error()
	for _, want := range []string{
		"halogen: the admin panel's Content Security Policy: its script-src: the panel's scripts run only its own, so it can't allow 'unsafe-eval'",
		"its script-src: the panel's scripts run only its own, so it can't allow *",
		"its style-src: the panel's style elements need the nonce, so it can't allow 'UNSAFE-INLINE'",
		`its img-src: "https://a.example.com https://b.example.com" isn't one source`,
		`its img-src: "" isn't one source`,
		`its img-src: "https://c.example.com;" isn't one source`,
		`"default-src" isn't a directive that takes the host's sources`,
	} {
		if !strings.Contains(message, want) {
			t.Errorf("the boot doesn't say %q:\n%s", want, message)
		}
	}
}

func TestAConfigureThatDropsAnEarlierSourceStopsTheBoot(t *testing.T) {
	panel := NewPanel("admin", func() auth.Ability[storyUser] { return func(context.Context, *storyUser) error { return nil } }).
		ContentSecurityPolicy(func(csp *ContentSecurityPolicy) *ContentSecurityPolicy {
			return csp.Add(DirectiveImgSrc, "https://cdn.example.com")
		}).
		ContentSecurityPolicy(func(csp *ContentSecurityPolicy) *ContentSecurityPolicy {
			return csp.Add(DirectiveFontSrc, "https://fonts.example.com")
		})
	if problems := panel.setterProblems(); len(problems) > 0 {
		t.Fatalf("two calls that add don't boot: %v", problems)
	}
	if policy := csp.Header(panel.csp.sources, "abc", ""); !strings.Contains(policy, "img-src 'self' data: blob: https://cdn.example.com;") || !strings.Contains(policy, "font-src 'self' https://fonts.example.com;") {
		t.Errorf("the policy lost a call's source: %s", policy)
	}

	panel.ContentSecurityPolicy(func(*ContentSecurityPolicy) *ContentSecurityPolicy {
		return (&ContentSecurityPolicy{}).Add(DirectiveImgSrc, "https://other.example.com")
	})
	if problems := panel.setterProblems(); len(problems) != 1 || !strings.Contains(problems[0].Error(), "halogen: the admin panel: its ContentSecurityPolicy drops a source that an earlier call allowed") {
		t.Errorf("a policy built anew boots with %v", problems)
	}
}

func TestAReportToTakesOneURL(t *testing.T) {
	refused := (&ContentSecurityPolicy{}).ReportTo("https://reports.example.com/a, https://reports.example.com/b")
	if len(refused.problems) != 1 || !strings.Contains(refused.problems[0].Error(), "isn't one URL") {
		t.Errorf("the problems are %v", refused.problems)
	}
}
