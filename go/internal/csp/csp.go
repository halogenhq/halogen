// Package csp is the engine of a panel's Content-Security-Policy header: the
// directives that take a host's sources, the check of each source, the
// header's assembly with the request's nonce, and the reports of what the
// policy refused.
package csp

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"io"
	"log/slog"
	"net/http"
	"slices"
	"strings"
	"unicode"

	"go.laravel.com/web"
)

// ReportGroup is the Reporting API's name of the endpoint that receives the
// reports.
const ReportGroup = "halogen-csp"

var directives = []string{
	"script-src", "style-src", "img-src", "font-src", "connect-src", "media-src", "frame-src", "worker-src", "frame-ancestors",
}

// IsDirective reports whether name is a directive that takes a host's
// sources.
func IsDirective(name string) bool {
	return slices.Contains(directives, name)
}

// IsOneValue reports whether value holds no whitespace, semicolon or comma,
// which would end a directive or the policy.
func IsOneValue(value string) bool {
	return value != "" && !strings.ContainsFunc(value, func(r rune) bool { return unicode.IsSpace(r) || r == ';' || r == ',' })
}

// SourceProblem says why directive can't take source, or "" when it can.
func SourceProblem(directive, source string) string {
	if !IsOneValue(source) {
		return fmt.Sprintf("%q isn't one source: give one origin, scheme or keyword at a time", source)
	}
	unsafe := func(keywords ...string) bool {
		return slices.ContainsFunc(keywords, func(keyword string) bool { return strings.EqualFold(source, keyword) })
	}
	switch {
	case directive == "script-src" && unsafe("'unsafe-eval'", "'unsafe-inline'", "'unsafe-hashes'", "*"):
		return fmt.Sprintf("the panel's scripts run only its own, so it can't allow %s", source)
	case directive == "style-src" && unsafe("'unsafe-inline'"):
		return fmt.Sprintf("the panel's style elements need the nonce, so it can't allow %s", source)
	}

	return ""
}

// Allows reports whether one of the sources that the host added to directive
// allows url, a URL with an origin or a data: URL.
func Allows(added map[string][]string, directive, url string) bool {
	scheme, _, _ := strings.Cut(url, ":")

	return slices.ContainsFunc(added[directive], func(source string) bool {
		source = strings.TrimRight(source, "/")
		rest, isUnder := strings.CutPrefix(url, source)

		return source == "*" || strings.EqualFold(source, scheme+":") || isUnder && (rest == "" || strings.ContainsRune("/?#", rune(rest[0])))
	})
}

// Header returns the header's value with the request's nonce, the sources
// that the host added by their directive, and the URL that the reports go
// to, if any.
func Header(added map[string][]string, nonce, reportURL string) string {
	nonced := "'nonce-" + nonce + "'"
	styles := []string{"'self'", nonced}
	own := []struct {
		name, directive string
		sources         []string
	}{
		{"default-src", "", []string{"'self'"}},
		{"script-src", "script-src", []string{nonced, "'strict-dynamic'"}},
		// Browsers that know style-src-elem and style-src-attr read those.
		{"style-src", "style-src", styles},
		{"style-src-elem", "style-src", styles},
		{"style-src-attr", "", []string{"'unsafe-inline'"}},
		{"img-src", "img-src", []string{"'self'", "data:", "blob:"}},
		{"font-src", "font-src", []string{"'self'"}},
		{"connect-src", "connect-src", []string{"'self'"}},
		{"media-src", "media-src", nil},
		{"frame-src", "frame-src", nil},
		{"worker-src", "worker-src", nil},
		{"object-src", "", []string{"'none'"}},
		{"base-uri", "", []string{"'none'"}},
		{"form-action", "", []string{"'self'"}},
		{"frame-ancestors", "frame-ancestors", []string{"'self'"}},
	}
	policy := make([]string, 0, len(own))
	for _, d := range own {
		sources, extra := d.sources, added[d.directive]
		// A directive that the panel leaves to default-src appears once the
		// host adds to it.
		if len(sources) == 0 && len(extra) == 0 {
			continue
		}
		if len(sources) == 0 {
			sources = []string{"'self'"}
		}
		policy = append(policy, d.name+" "+strings.Join(append(slices.Clone(sources), extra...), " "))
	}
	if reportURL != "" {
		policy = append(policy, "report-uri "+reportURL, "report-to "+ReportGroup)
	}

	return strings.Join(policy, "; ")
}

// StoreReport logs the browsers' reports of what a panel's policy refused.
// It takes the Reporting API's application/reports+json list, one report of
// that shape, as Safari sends, and report-uri's application/csp-report
// object, logs up to 20 violations of each, and answers 204, or 400 to a
// body that is none of them.
func StoreReport(r *web.Request) *web.Response {
	body, err := io.ReadAll(r.Body)
	if err != nil {
		return web.Fail(err)
	}
	found, ok := violations(body)
	if !ok {
		return web.Abort(http.StatusBadRequest)
	}
	for _, violation := range found[:min(len(found), 20)] {
		slog.WarnContext(r, "Panel Content Security Policy violation",
			"page", violation.page, "directive", violation.directive, "blocked", violation.blocked,
			"source", violation.source, "disposition", violation.disposition)
	}

	return web.NoContent()
}

// Never a query string, which may hold what a user searched for, nor the sample of the refused code.
type violation struct {
	page, directive, blocked, source, disposition string
}

func violations(body []byte) ([]violation, bool) {
	var list []struct {
		Type string                    `json:"type"`
		Body map[string]jsontext.Value `json:"body"`
	}
	if json.Unmarshal(body, &list) == nil {
		var found []violation
		for _, report := range list {
			if report.Type == "csp-violation" {
				found = append(found, violationOf(report.Body))
			}
		}
		return found, true
	}
	var object struct {
		Type   string                    `json:"type"`
		Body   map[string]jsontext.Value `json:"body"`
		Report map[string]jsontext.Value `json:"csp-report"`
	}
	if json.Unmarshal(body, &object) == nil {
		switch {
		case object.Report != nil:
			return []violation{violationOf(object.Report)}, true
		// Safari sends one report of the Reporting API's shape, rather than a list of them.
		case object.Type == "csp-violation":
			return []violation{violationOf(object.Body)}, true
		}
	}

	return nil, false
}

func violationOf(report map[string]jsontext.Value) violation {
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

	return violation{
		page:        withoutQuery(text("documentURL", "document-uri")),
		directive:   text("effectiveDirective", "effective-directive"),
		blocked:     withoutQuery(text("blockedURL", "blocked-uri")),
		source:      source,
		disposition: text("disposition"),
	}
}
