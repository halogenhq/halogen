package halogen

import (
	"context"
	"strings"
	"testing"
)

func TestTheDefaultPolicyRunsOnlyTheNoncedScriptsAndStyleElements(t *testing.T) {
	want := "default-src 'self'; script-src 'nonce-abc' 'strict-dynamic'; style-src 'self' 'nonce-abc'; " +
		"style-src-elem 'self' 'nonce-abc'; style-src-attr 'unsafe-inline'; img-src 'self' data: blob:; " +
		"font-src 'self'; connect-src 'self'; object-src 'none'; base-uri 'none'; form-action 'self'; " +
		"frame-ancestors 'self'"
	if got := (&ContentSecurityPolicy{}).header("abc", ""); got != want {
		t.Errorf("the policy is\n%s\nwant\n%s", got, want)
	}
}

func TestTheHostAddsSourcesAfterThePanelsOwn(t *testing.T) {
	policy := (&ContentSecurityPolicy{}).
		Add(DirectiveImgSrc, "https://cdn.example.com").
		Add(DirectiveImgSrc, "https://avatars.example.com").
		Add(DirectiveStyleSrc, "https://fonts.example.com").
		Add(DirectiveFrameSrc, "https://www.youtube-nocookie.com").
		Add(DirectiveFrameAncestors, "https://intranet.example.com").
		header("abc", "")
	for _, want := range []string{
		"; img-src 'self' data: blob: https://cdn.example.com https://avatars.example.com;",
		"; style-src-elem 'self' 'nonce-abc' https://fonts.example.com;",
		"; frame-src 'self' https://www.youtube-nocookie.com;",
	} {
		if !strings.Contains(policy, want) {
			t.Errorf("the policy doesn't hold %q:\n%s", want, policy)
		}
	}
	if !strings.HasSuffix(policy, "; frame-ancestors 'self' https://intranet.example.com") || strings.Contains(policy, "worker-src") {
		t.Errorf("the policy is %s", policy)
	}
}

func TestAPolicyThatWouldLetScriptsRunStopsTheBoot(t *testing.T) {
	panel := NewPanel("admin", func(context.Context, *storyUser) error { return nil }).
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
	panel := NewPanel("admin", func(context.Context, *storyUser) error { return nil }).
		ContentSecurityPolicy(func(csp *ContentSecurityPolicy) *ContentSecurityPolicy {
			return csp.Add(DirectiveImgSrc, "https://cdn.example.com")
		}).
		ContentSecurityPolicy(func(csp *ContentSecurityPolicy) *ContentSecurityPolicy {
			return csp.Add(DirectiveFontSrc, "https://fonts.example.com")
		})
	if problems := panel.setterProblems(); len(problems) > 0 {
		t.Fatalf("two calls that add don't boot: %v", problems)
	}
	if policy := panel.csp.header("abc", ""); !strings.Contains(policy, "img-src 'self' data: blob: https://cdn.example.com;") || !strings.Contains(policy, "font-src 'self' https://fonts.example.com;") {
		t.Errorf("the policy lost a call's source: %s", policy)
	}

	panel.ContentSecurityPolicy(func(*ContentSecurityPolicy) *ContentSecurityPolicy {
		return (&ContentSecurityPolicy{}).Add(DirectiveImgSrc, "https://other.example.com")
	})
	if problems := panel.setterProblems(); len(problems) != 1 || !strings.Contains(problems[0].Error(), "halogen: the admin panel: its ContentSecurityPolicy drops a source that an earlier call allowed") {
		t.Errorf("a policy built anew boots with %v", problems)
	}
}

func TestAReportingPolicyNamesWhereTheReportsGo(t *testing.T) {
	policy := (&ContentSecurityPolicy{}).header("abc", "https://reports.example.com/csp")
	if !strings.HasSuffix(policy, "; frame-ancestors 'self'; report-uri https://reports.example.com/csp; report-to halogen-csp") {
		t.Errorf("the policy is %s", policy)
	}
	refused := (&ContentSecurityPolicy{}).ReportTo("https://reports.example.com/a, https://reports.example.com/b")
	if len(refused.problems) != 1 || !strings.Contains(refused.problems[0].Error(), "isn't one URL") {
		t.Errorf("the problems are %v", refused.problems)
	}
}

func TestAReportLogsWhereAndWhatThePolicyRefusedWithoutAQuery(t *testing.T) {
	api := `[
		{"type": "csp-violation", "body": {"documentURL": "https://forge.test/admin/posts?search=secret", "effectiveDirective": "img-src",
			"blockedURL": "https://tracker.example/pixel.gif?id=7", "sourceFile": "https://forge.test/app.js?v=1", "lineNumber": 12,
			"disposition": "enforce", "sample": "secret code"}},
		{"type": "deprecation", "body": {}}
	]`
	violations, ok := cspViolations([]byte(api))
	want := cspViolation{page: "https://forge.test/admin/posts", directive: "img-src", blocked: "https://tracker.example/pixel.gif", source: "https://forge.test/app.js:12", disposition: "enforce"}
	if !ok || len(violations) != 1 || violations[0] != want {
		t.Errorf("the violations are %+v", violations)
	}
	older := `{"csp-report": {"document-uri": "https://forge.test/admin", "effective-directive": "script-src-elem", "blocked-uri": "inline", "disposition": "report"}}`
	if violations, ok := cspViolations([]byte(older)); !ok || len(violations) != 1 || violations[0].directive != "script-src-elem" || violations[0].blocked != "inline" {
		t.Errorf("the violations are %+v", violations)
	}
	for _, body := range []string{`"a report"`, `{"report": {}}`, `not json`} {
		if _, ok := cspViolations([]byte(body)); ok {
			t.Errorf("%s reads as a report", body)
		}
	}
}
