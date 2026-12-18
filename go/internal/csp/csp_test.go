package csp

import (
	"strings"
	"testing"
)

func TestTheDefaultPolicyRunsOnlyTheNoncedScriptsAndStyleElements(t *testing.T) {
	want := "default-src 'self'; script-src 'nonce-abc' 'strict-dynamic'; style-src 'self' 'nonce-abc'; " +
		"style-src-elem 'self' 'nonce-abc'; style-src-attr 'unsafe-inline'; img-src 'self' data: blob:; " +
		"font-src 'self'; connect-src 'self'; object-src 'none'; base-uri 'none'; form-action 'self'; " +
		"frame-ancestors 'self'"
	if got := Header(nil, "abc", ""); got != want {
		t.Errorf("the policy is\n%s\nwant\n%s", got, want)
	}
}

func TestTheHostAddsSourcesAfterThePanelsOwn(t *testing.T) {
	policy := Header(map[string][]string{
		"img-src":         {"https://cdn.example.com", "https://avatars.example.com"},
		"style-src":       {"https://fonts.example.com"},
		"frame-src":       {"https://www.youtube-nocookie.com"},
		"frame-ancestors": {"https://intranet.example.com"},
	}, "abc", "")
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

func TestAReportingPolicyNamesWhereTheReportsGo(t *testing.T) {
	policy := Header(nil, "abc", "https://reports.example.com/csp")
	if !strings.HasSuffix(policy, "; frame-ancestors 'self'; report-uri https://reports.example.com/csp; report-to halogen-csp") {
		t.Errorf("the policy is %s", policy)
	}
}

func TestAReportLogsWhereAndWhatThePolicyRefusedWithoutAQuery(t *testing.T) {
	api := `[
		{"type": "csp-violation", "body": {"documentURL": "https://forge.test/admin/posts?search=secret", "effectiveDirective": "img-src",
			"blockedURL": "https://tracker.example/pixel.gif?id=7", "sourceFile": "https://forge.test/app.js?v=1", "lineNumber": 12,
			"disposition": "enforce", "sample": "secret code"}},
		{"type": "deprecation", "body": {}}
	]`
	found, ok := violations([]byte(api))
	want := violation{page: "https://forge.test/admin/posts", directive: "img-src", blocked: "https://tracker.example/pixel.gif", source: "https://forge.test/app.js:12", disposition: "enforce"}
	if !ok || len(found) != 1 || found[0] != want {
		t.Errorf("the violations are %+v", found)
	}
	older := `{"csp-report": {"document-uri": "https://forge.test/admin", "effective-directive": "script-src-elem", "blocked-uri": "inline", "disposition": "report"}}`
	if found, ok := violations([]byte(older)); !ok || len(found) != 1 || found[0].directive != "script-src-elem" || found[0].blocked != "inline" {
		t.Errorf("the violations are %+v", found)
	}
	safari := `{"type": "csp-violation", "url": "https://forge.test/admin/meetups", "body": {"documentURL": "https://forge.test/admin/meetups?page=2",
		"effectiveDirective": "style-src-elem", "blockedURL": "inline", "disposition": "enforce"}}`
	if found, ok := violations([]byte(safari)); !ok || len(found) != 1 || found[0].page != "https://forge.test/admin/meetups" || found[0].directive != "style-src-elem" {
		t.Errorf("Safari's report reads as %+v", found)
	}
	for _, body := range []string{`"a report"`, `{"report": {}}`, `{"type": "deprecation", "body": {}}`, `not json`} {
		if _, ok := violations([]byte(body)); ok {
			t.Errorf("%s reads as a report", body)
		}
	}
}
