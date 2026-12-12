package halogen

import (
	"crypto/rand"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"io"
	"log/slog"
	"net/http"
	"slices"
	"strings"
	"unicode"

	"go.laravel.com/urls"
	"go.laravel.com/vite"
	"go.laravel.com/web"
)

// Directive is a directive of the panel's ContentSecurityPolicy that the
// host adds sources to, by its name in the header.
type Directive string

// The directives that take the host's sources.
const (
	// DirectiveScriptSrc is script-src. Browsers that know 'strict-dynamic'
	// ignore host sources there, and load only the scripts that the panel's
	// own load.
	DirectiveScriptSrc Directive = "script-src"
	// DirectiveStyleSrc is style-src and style-src-elem: stylesheets on
	// another origin, such as a map's.
	DirectiveStyleSrc Directive = "style-src"
	// DirectiveImgSrc is img-src: images, such as avatars served from a CDN.
	DirectiveImgSrc Directive = "img-src"
	// DirectiveFontSrc is font-src: fonts that a stylesheet loads from
	// another origin.
	DirectiveFontSrc Directive = "font-src"
	// DirectiveConnectSrc is connect-src: the origins that the page's
	// scripts fetch from.
	DirectiveConnectSrc Directive = "connect-src"
	// DirectiveMediaSrc is media-src: audio and video.
	DirectiveMediaSrc Directive = "media-src"
	// DirectiveFrameSrc is frame-src: the pages that the panel embeds, such
	// as a video player.
	DirectiveFrameSrc Directive = "frame-src"
	// DirectiveWorkerSrc is worker-src: web workers.
	DirectiveWorkerSrc Directive = "worker-src"
	// DirectiveFrameAncestors is frame-ancestors: the pages that may embed
	// the panel, only its own origin unless added.
	DirectiveFrameAncestors Directive = "frame-ancestors"
)

// directives are the directives that take the host's sources, in the
// header's order.
var directives = []Directive{
	DirectiveScriptSrc, DirectiveStyleSrc, DirectiveImgSrc, DirectiveFontSrc, DirectiveConnectSrc,
	DirectiveMediaSrc, DirectiveFrameSrc, DirectiveWorkerSrc, DirectiveFrameAncestors,
}

// ContentSecurityPolicy is the Content-Security-Policy header that the panel
// sends with each response. Its scripts and style elements run only with the
// request's nonce, which the root view puts on its tags, and its scripts also
// when those load them:
//
//	default-src 'self'; script-src 'nonce-…' 'strict-dynamic'; style-src 'self' 'nonce-…';
//	style-src-elem 'self' 'nonce-…'; style-src-attr 'unsafe-inline'; img-src 'self' data: blob:;
//	font-src 'self'; connect-src 'self'; object-src 'none'; base-uri 'none'; form-action 'self';
//	frame-ancestors 'self'
//
// No script is evaluated from a string, so the policy has no 'unsafe-eval'.
// The style elements that the renderer adds as it runs read the nonce from
// the page's csp-nonce meta tag. Only style attributes keep 'unsafe-inline'.
// Add the origins that the host's content needs with
// Panel.ContentSecurityPolicy.
type ContentSecurityPolicy struct {
	sources  map[Directive][]string
	problems []error
	// reports is where the browsers send the reports of what the policy
	// refused: a URL, reportsPanel for the panel's own route, or none.
	reports    string
	reportOnly bool
}

// reportsPanel is the reports' destination that ReportToPanel sets, which no
// URL is.
const reportsPanel = " panel"

// cspReportsPath is the path under the panel that ReportToPanel sends the
// reports to.
const cspReportsPath = "/csp-reports"

// reportGroup is the Reporting API's name of the endpoint that receives the
// reports.
const reportGroup = "halogen-csp"

// ReportTo asks browsers to report each violation to url, such as a
// reporting service's endpoint, with the policy's report-to, which the
// Reporting-Endpoints header names, and the older report-uri, which the
// browsers without the Reporting API read. A url that is empty or holds
// whitespace, a semicolon or a comma stops the boot.
func (c *ContentSecurityPolicy) ReportTo(url string) *ContentSecurityPolicy {
	if url == "" || strings.ContainsFunc(url, func(r rune) bool { return unicode.IsSpace(r) || r == ';' || r == ',' }) {
		c.problems = append(c.problems, fmt.Errorf("its ReportTo(%q) isn't one URL: give the endpoint's URL alone", url))
		return c
	}
	c.reports = url

	return c
}

// ReportToPanel asks browsers to report each violation to the panel's own
// POST {panel}/csp-reports, which logs it at the warning level, with the
// page's path, the directive, the refused source and where in which script
// it happened, and never the page's query or a sample of the refused code.
// Each address sends at most 60 reports a minute, of at most 64 KB.
func (c *ContentSecurityPolicy) ReportToPanel() *ContentSecurityPolicy {
	c.reports = reportsPanel

	return c
}

// ReportOnly sends the policy as Content-Security-Policy-Report-Only:
// browsers report what it would refuse, and refuse nothing. Roll a stricter
// policy out with it, with ReportTo or ReportToPanel, then enforce it once
// the reports are quiet.
func (c *ContentSecurityPolicy) ReportOnly() *ContentSecurityPolicy {
	c.reportOnly = true

	return c
}

// Add allows sources, such as https://cdn.example.com or https:, in
// directive beside the panel's own. The panel fails to boot when a source is
// empty or holds whitespace, a semicolon or a comma, which would end the
// directive or the policy, when it adds 'unsafe-eval', 'unsafe-inline',
// 'unsafe-hashes' or * to script-src, which the panel's strict scripts never
// allow, or 'unsafe-inline' to style-src, whose elements need the nonce.
func (c *ContentSecurityPolicy) Add(directive Directive, sources ...string) *ContentSecurityPolicy {
	if !slices.Contains(directives, directive) {
		c.problems = append(c.problems, fmt.Errorf("%q isn't a directive that takes the host's sources: use a Directive constant, such as DirectiveImgSrc", directive))
		return c
	}
	for _, source := range sources {
		if problem := sourceProblem(directive, source); problem != "" {
			c.problems = append(c.problems, fmt.Errorf("its %s: %s", directive, problem))
			continue
		}
		if c.sources == nil {
			c.sources = map[Directive][]string{}
		}
		c.sources[directive] = append(c.sources[directive], source)
	}

	return c
}

// sourceProblem says why directive can't take source, or "" when it can.
func sourceProblem(directive Directive, source string) string {
	if source == "" || strings.ContainsFunc(source, func(r rune) bool { return unicode.IsSpace(r) || r == ';' || r == ',' }) {
		return fmt.Sprintf("%q isn't one source: give one origin, scheme or keyword at a time", source)
	}
	unsafe := func(keywords ...string) bool {
		return slices.ContainsFunc(keywords, func(keyword string) bool { return strings.EqualFold(source, keyword) })
	}
	switch {
	case directive == DirectiveScriptSrc && unsafe("'unsafe-eval'", "'unsafe-inline'", "'unsafe-hashes'", "*"):
		return fmt.Sprintf("the panel's scripts run only its own, so it can't allow %s", source)
	case directive == DirectiveStyleSrc && unsafe("'unsafe-inline'"):
		return fmt.Sprintf("the panel's style elements need the nonce, so it can't allow %s", source)
	}

	return ""
}

// clone returns a copy of the policy that Add changes apart.
func (c *ContentSecurityPolicy) clone() *ContentSecurityPolicy {
	copied := &ContentSecurityPolicy{problems: slices.Clone(c.problems), sources: map[Directive][]string{}, reports: c.reports, reportOnly: c.reportOnly}
	for directive, sources := range c.sources {
		copied.sources[directive] = slices.Clone(sources)
	}

	return copied
}

// keepsSourcesOf reports whether the policy allows every source that
// earlier allows.
func (c *ContentSecurityPolicy) keepsSourcesOf(earlier *ContentSecurityPolicy) bool {
	for directive, sources := range earlier.sources {
		for _, source := range sources {
			if !slices.Contains(c.sources[directive], source) {
				return false
			}
		}
	}

	return true
}

// header returns the header's value with the request's nonce, and the URL
// that the reports go to, if any.
func (c *ContentSecurityPolicy) header(nonce, reportURL string) string {
	nonced := "'nonce-" + nonce + "'"
	styles := []string{"'self'", nonced}
	own := []struct {
		name      string
		directive Directive
		sources   []string
	}{
		{"default-src", "", []string{"'self'"}},
		{"script-src", DirectiveScriptSrc, []string{nonced, "'strict-dynamic'"}},
		// Browsers that know style-src-elem and style-src-attr read those.
		{"style-src", DirectiveStyleSrc, styles},
		{"style-src-elem", DirectiveStyleSrc, styles},
		{"style-src-attr", "", []string{"'unsafe-inline'"}},
		{"img-src", DirectiveImgSrc, []string{"'self'", "data:", "blob:"}},
		{"font-src", DirectiveFontSrc, []string{"'self'"}},
		{"connect-src", DirectiveConnectSrc, []string{"'self'"}},
		{"media-src", DirectiveMediaSrc, nil},
		{"frame-src", DirectiveFrameSrc, nil},
		{"worker-src", DirectiveWorkerSrc, nil},
		{"object-src", "", []string{"'none'"}},
		{"base-uri", "", []string{"'none'"}},
		{"form-action", "", []string{"'self'"}},
		{"frame-ancestors", DirectiveFrameAncestors, []string{"'self'"}},
	}
	policy := make([]string, 0, len(own))
	for _, d := range own {
		added := c.sources[d.directive]
		// A directive that the panel leaves to default-src appears once the
		// host adds to it.
		if len(d.sources) == 0 && len(added) == 0 {
			continue
		}
		sources := d.sources
		if len(sources) == 0 {
			sources = []string{"'self'"}
		}
		policy = append(policy, d.name+" "+strings.Join(append(slices.Clone(sources), added...), " "))
	}
	if reportURL != "" {
		policy = append(policy, "report-uri "+reportURL, "report-to "+reportGroup)
	}

	return strings.Join(policy, "; ")
}

// ContentSecurityPolicy adds sources to the panel's strict
// ContentSecurityPolicy, which every response of the panel carries, such as
// the CDN that serves the users' avatars:
//
//	panel.ContentSecurityPolicy(func(csp *halogen.ContentSecurityPolicy) *halogen.ContentSecurityPolicy {
//		return csp.Add(halogen.DirectiveImgSrc, "https://cdn.example.com")
//	})
//
// configure receives the policy as the calls before it left it, the host's
// and then its plugins', so a plugin that allows its CDN keeps the host's
// sources. The panel fails to boot when configure drops a source that an
// earlier call allowed, as a policy built anew would, and when a plugin
// changes where the reports go, or whether the policy only reports, after
// the host set it.
func (p *Panel[U]) ContentSecurityPolicy(configure func(csp *ContentSecurityPolicy) *ContentSecurityPolicy) *Panel[U] {
	policy := configure(p.csp.clone())
	if policy == nil || !policy.keepsSourcesOf(&p.csp) {
		p.checks.problem(fmt.Errorf("its ContentSecurityPolicy drops a source that an earlier call allowed: add to the policy that the function receives, rather than building another"))
		return p
	}
	if p.checks.plugin != nil && (policy.reports != p.csp.reports || policy.reportOnly != p.csp.reportOnly) && (p.csp.reports != "" || p.csp.reportOnly) {
		p.checks.problem(errors.New("it changes where the Content Security Policy's reports go, or whether the policy only reports, after the host set them: leave them to the host"))
	}
	p.csp = *policy

	return p
}

// sendContentSecurityPolicy gives each request a nonce, which the root view
// puts on its tags, and appends the panel's policy with it to the response,
// so that a page that forbids more keeps its own policy too.
func (p *Panel[U]) sendContentSecurityPolicy(r *web.Request, next web.Next) *web.Response {
	nonce := rand.Text()
	res := next(r.WithContext(vite.WithCSPNonce(r.Context(), nonce)))
	reportURL := p.served.reports
	if reportURL == reportsPanel {
		reportURL = urls.To(r, p.path+cspReportsPath)
	}
	name := "Content-Security-Policy"
	if p.served.reportOnly {
		name = "Content-Security-Policy-Report-Only"
	}
	res.Header.Add(name, p.served.header(nonce, reportURL))
	if reportURL != "" {
		res.Header.Set("Reporting-Endpoints", reportGroup+`="`+reportURL+`"`)
	}

	return res
}

// storeCSPReport logs the browsers' reports of what the panel's policy
// refused, POST {panel}/csp-reports, which ReportToPanel adds outside the
// session, since browsers send the reports without the page's cookies and
// CSRF token. It takes both the Reporting API's application/reports+json
// list and report-uri's application/csp-report object, logs up to 20
// violations of each, and answers 204, or 400 to a body that is neither.
func storeCSPReport(r *web.Request) *web.Response {
	body, err := io.ReadAll(r.Body)
	if err != nil {
		return web.Fail(err)
	}
	violations, ok := cspViolations(body)
	if !ok {
		return web.Abort(http.StatusBadRequest)
	}
	for _, violation := range violations[:min(len(violations), 20)] {
		slog.WarnContext(r, "Panel Content Security Policy violation",
			"page", violation.page, "directive", violation.directive, "blocked", violation.blocked,
			"source", violation.source, "disposition", violation.disposition)
	}

	return web.NoContent()
}

// cspViolation is what the panel logs of one violation: never a query
// string, which may hold what a user searched for, nor the sample of the
// refused code.
type cspViolation struct {
	page, directive, blocked, source, disposition string
}

// cspViolations returns the violations of a report's body: a Reporting API
// list of csp-violation reports, or a report-uri object, and false for
// anything else.
func cspViolations(body []byte) ([]cspViolation, bool) {
	var list []struct {
		Type string                    `json:"type"`
		Body map[string]jsontext.Value `json:"body"`
	}
	if json.Unmarshal(body, &list) == nil {
		var violations []cspViolation
		for _, report := range list {
			if report.Type == "csp-violation" {
				violations = append(violations, violationOf(report.Body))
			}
		}
		return violations, true
	}
	var object map[string]map[string]jsontext.Value
	if json.Unmarshal(body, &object) == nil {
		if report, ok := object["csp-report"]; ok {
			return []cspViolation{violationOf(report)}, true
		}
	}

	return nil, false
}

// violationOf reads a violation from report, under the Reporting API's
// names or report-uri's.
func violationOf(report map[string]jsontext.Value) cspViolation {
	text := func(keys ...string) string {
		for _, key := range keys {
			if value, ok := report[key]; ok {
				var text string
				if json.Unmarshal(value, &text) == nil {
					return text
				}
				return string(value)
			}
		}
		return ""
	}
	withoutQuery := func(url string) string {
		url, _, _ = strings.Cut(url, "#")
		url, _, _ = strings.Cut(url, "?")
		return url
	}
	source := withoutQuery(text("sourceFile", "source-file"))
	if line := text("lineNumber", "line-number"); line != "" {
		source += ":" + line
	}

	return cspViolation{
		page:        withoutQuery(text("documentURL", "document-uri")),
		directive:   text("effectiveDirective", "effective-directive"),
		blocked:     withoutQuery(text("blockedURL", "blocked-uri")),
		source:      source,
		disposition: text("disposition"),
	}
}
