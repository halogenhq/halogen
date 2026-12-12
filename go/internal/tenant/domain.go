package tenant

import (
	"fmt"
	"strings"
)

// domainParameter is the parameter that a tenant domain holds once, as one
// label of its host.
const domainParameter = "{tenant}"

// DomainProblem returns what keeps domain from being a tenant domain, a host
// of labels with one {tenant} label and at least two labels, such as
// {tenant}.example.com, or "" when it is one. A scheme, a port, a path or
// another parameter is a problem.
func DomainProblem(domain string) string {
	problem := fmt.Sprintf("its tenant domain %q isn't a host with one {tenant} label, such as {tenant}.example.com", domain)
	labels := strings.Split(domain, ".")
	parameters := 0
	for _, label := range labels {
		if label == domainParameter {
			parameters++
		} else if !IsHostLabel(label) {
			return problem
		}
	}
	if parameters != 1 || len(labels) < 2 {
		return problem
	}

	return ""
}

// IsHostLabel reports whether label is one label of a host, as Laravel for
// Go's domain routes read one: letters, digits, - and _.
func IsHostLabel(label string) bool {
	if label == "" {
		return false
	}
	for _, c := range label {
		if !(c >= 'a' && c <= 'z' || c >= 'A' && c <= 'Z' || c >= '0' && c <= '9' || c == '-' || c == '_') {
			return false
		}
	}

	return true
}
