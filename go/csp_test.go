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
		ContentSecurityPolicy(DirectiveScriptSrc, "'unsafe-eval'", "*").
		ContentSecurityPolicy(DirectiveStyleSrc, "'UNSAFE-INLINE'").
		ContentSecurityPolicy(DirectiveImgSrc, "https://a.example.com https://b.example.com", "", "https://c.example.com;").
		ContentSecurityPolicy(Directive("default-src"), "https:")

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

func TestEachCallAddsToTheSourcesBeforeIt(t *testing.T) {
	panel := NewPanel("admin", func() auth.Ability[storyUser] { return func(context.Context, *storyUser) error { return nil } }).
		ContentSecurityPolicy(DirectiveImgSrc, "https://cdn.example.com").
		ContentSecurityPolicy(DirectiveImgSrc, "https://avatars.example.com").
		ContentSecurityPolicy(DirectiveFontSrc, "https://fonts.example.com")
	if problems := panel.engine.setterProblems(); len(problems) > 0 {
		t.Fatalf("three calls that add don't boot: %v", problems)
	}
	if policy := csp.Header(panel.engine.csp.sources, "abc", ""); !strings.Contains(policy, "img-src 'self' data: blob: https://cdn.example.com https://avatars.example.com;") || !strings.Contains(policy, "font-src 'self' https://fonts.example.com;") {
		t.Errorf("the policy lost a call's source: %s", policy)
	}
}

func TestAReportToTakesOneURL(t *testing.T) {
	panel := NewPanel("admin", func() auth.Ability[storyUser] { return func(context.Context, *storyUser) error { return nil } }).
		ContentSecurityPolicyReportTo("https://reports.example.com/a, https://reports.example.com/b")
	if problems := panel.engine.setterProblems(); len(problems) != 1 || !strings.Contains(problems[0].Error(), "isn't one URL") {
		t.Errorf("the problems are %v", problems)
	}
}
