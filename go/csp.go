package halogen

import (
	"crypto/rand"
	"fmt"
	"maps"
	"slices"
	"strings"

	"go.laravel.com/config"
	"go.laravel.com/urls"
	"go.laravel.com/vite"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/csp"
)

// Directive is a directive of the panel's Content Security Policy that the
// host adds sources to with Panel.ContentSecurityPolicy, by its name in the
// header.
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

type contentSecurityPolicy struct {
	sources    map[string][]string
	disks      []string
	problems   []error
	reports    string
	reportOnly bool
}

// No URL is reportsPanel, which sends the reports to the panel's own route.
const reportsPanel = " panel"

const cspReportsPath = "/csp-reports"

func (c *contentSecurityPolicy) add(directive Directive, sources ...string) {
	if !csp.IsDirective(string(directive)) {
		c.problems = append(c.problems, fmt.Errorf("%q isn't a directive that takes the host's sources: use a Directive constant, such as DirectiveImgSrc", directive))
		return
	}
	for _, source := range sources {
		if problem := csp.SourceProblem(string(directive), source); problem != "" {
			c.problems = append(c.problems, fmt.Errorf("its %s: %s", directive, problem))
			continue
		}
		if c.sources == nil {
			c.sources = map[string][]string{}
		}
		c.sources[string(directive)] = append(c.sources[string(directive)], source)
	}
}

func (c *contentSecurityPolicy) clone() *contentSecurityPolicy {
	copied := &contentSecurityPolicy{disks: slices.Clone(c.disks), problems: slices.Clone(c.problems), sources: map[string][]string{}, reports: c.reports, reportOnly: c.reportOnly}
	for directive, sources := range c.sources {
		copied.sources[directive] = slices.Clone(sources)
	}

	return copied
}

// ContentSecurityPolicy allows sources, such as https://cdn.example.com or
// https:, in directive of the panel's strict Content Security Policy, which
// every response of the panel carries, beside the panel's own, such as the
// CDN that serves the users' avatars:
//
//	panel.ContentSecurityPolicy(halogen.DirectiveImgSrc, "https://cdn.example.com")
//
// The policy runs the panel's scripts and style elements only with the
// request's nonce, which the root view puts on its tags, and its scripts
// also when those load them:
//
//	default-src 'self'; script-src 'nonce-…' 'strict-dynamic'; style-src 'self' 'nonce-…';
//	style-src-elem 'self' 'nonce-…'; style-src-attr 'unsafe-inline'; img-src 'self' data: blob:;
//	font-src 'self'; connect-src 'self'; object-src 'none'; base-uri 'none'; form-action 'self';
//	frame-ancestors 'self'
//
// No script is evaluated from a string, so the policy has no 'unsafe-eval'.
// The style elements that the renderer adds as it runs read the nonce from
// the page's csp-nonce meta tag. Only style attributes keep 'unsafe-inline'.
// Each call adds to the sources of the calls before it, the host's and then
// its plugins'. The panel fails to boot when a source is empty or holds
// whitespace, a semicolon or a comma, which would end the directive or the
// policy, when it adds 'unsafe-eval', 'unsafe-inline', 'unsafe-hashes' or *
// to script-src, which the panel's strict scripts never allow, or
// 'unsafe-inline' to style-src, whose elements need the nonce.
func (p *Panel[U]) ContentSecurityPolicy(directive Directive, sources ...string) *Panel[U] {
	p.engine.csp.add(directive, sources...)

	return p
}

// ContentSecurityPolicyReportTo asks browsers to report each violation of the
// panel's Content Security Policy to url, such as a reporting service's
// endpoint, with the policy's report-to, which the Reporting-Endpoints
// header names, and the older report-uri, which the browsers without the
// Reporting API read. The panel fails to boot when url is empty or holds
// whitespace, a semicolon or a comma, and when a plugin sets where the
// reports go after the host or another plugin did.
func (p *Panel[U]) ContentSecurityPolicyReportTo(url string) *Panel[U] {
	p.engine.checks.sets("ContentSecurityPolicyReportTo")
	if !csp.IsOneValue(url) {
		p.engine.csp.problems = append(p.engine.csp.problems, fmt.Errorf("its ContentSecurityPolicyReportTo(%q) isn't one URL: give the endpoint's URL alone", url))
		return p
	}
	p.engine.csp.reports = url

	return p
}

// ContentSecurityPolicyReportToPanel asks browsers to report each violation
// to the panel's own POST {panel}/csp-reports, which logs it at the warning
// level, with the page's path, the directive, the refused source and where
// in which script it happened, and never the page's query or a sample of the
// refused code. Each network sends at most 60 reports a minute, of at most
// 64 KB. It sets where the reports go, as ContentSecurityPolicyReportTo
// does.
func (p *Panel[U]) ContentSecurityPolicyReportToPanel() *Panel[U] {
	p.engine.checks.sets("ContentSecurityPolicyReportTo")
	p.engine.csp.reports = reportsPanel

	return p
}

// ContentSecurityPolicyReportOnly sends the policy as
// Content-Security-Policy-Report-Only: browsers report what it would
// refuse, and refuse nothing. Roll a stricter policy out with it and a
// report destination, then enforce it once the reports are quiet. Only the
// host sets it: the panel fails to boot when a plugin does.
func (p *Panel[U]) ContentSecurityPolicyReportOnly() *Panel[U] {
	p.engine.checks.hostOnly("ContentSecurityPolicyReportOnly")
	p.engine.csp.reportOnly = true

	return p
}

// The URL of the application's running Vite development server, which serves no page outside of debug mode.
func devServer(r *web.Request) (string, bool) {
	if !config.From(r).App.Debug {
		return "", false
	}

	return vite.From(r).HotURL()
}

// The policy is appended, so that a page that forbids more keeps its own too.
func (p *panel) sendContentSecurityPolicy(r *web.Request, next web.Next) *web.Response {
	nonce := rand.Text()
	res := next(r.WithContext(vite.WithCSPNonce(r.Context(), nonce)))
	reportURL := p.served.reports
	if reportURL == reportsPanel {
		reportURL = urls.To(r, p.basePath()+cspReportsPath)
	}
	name := "Content-Security-Policy"
	if p.served.reportOnly {
		name = "Content-Security-Policy-Report-Only"
	}
	sources := p.allowed()
	if url, isRunning := devServer(r); isRunning {
		// The socket of Vite's client. A policy can't name [::1], which Vite may listen on.
		socket := "ws:"
		if strings.HasPrefix(url, "https:") {
			socket = "wss:"
		}
		sources = maps.Clone(sources)
		if sources == nil {
			sources = map[string][]string{}
		}
		sources[string(DirectiveConnectSrc)] = append(slices.Clone(sources[string(DirectiveConnectSrc)]), socket)
	}
	res.Header.Add(name, csp.Header(sources, nonce, reportURL))
	if reportURL != "" {
		res.Header.Set("Reporting-Endpoints", csp.ReportGroup+`="`+reportURL+`"`)
	}

	return res
}
