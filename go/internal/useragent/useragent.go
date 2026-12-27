// Package useragent reads the browser and the system that a user agent
// names, by the rules of conformance/vectors/user-agents.json.
package useragent

import (
	"slices"
	"strings"

	"halogenhq.dev/halogen/schema"
)

// Agent is what a user agent names, each part empty when it doesn't.
type Agent struct {
	Browser, System string
	Kind            schema.DeviceKind
}

type rule struct {
	name string
	kind schema.DeviceKind
	// The user agent has one of tokens, and each of with.
	tokens, with []string
}

// In this order, since most browsers name Chrome and Safari too. An application's view of a page names Safari's engine
// without a version.
var browsers = []rule{
	{name: "Edge", tokens: []string{"Edg/", "EdgA/", "EdgiOS/"}},
	{name: "Opera", tokens: []string{"OPR/", "OPT/"}},
	{name: "Samsung Internet", tokens: []string{"SamsungBrowser/"}},
	{name: "Firefox", tokens: []string{"Firefox/", "FxiOS/"}},
	{name: "Chrome", tokens: []string{"Chrome/", "CriOS/"}},
	{name: "Safari", tokens: []string{"Safari/"}, with: []string{"Version/"}},
}

// In this order, since Android names Linux too.
var systems = []rule{
	{name: "iOS", kind: schema.DeviceKindMobile, tokens: []string{"iPhone", "iPad", "iPod"}},
	{name: "Android", kind: schema.DeviceKindMobile, tokens: []string{"Android"}},
	{name: "Windows", kind: schema.DeviceKindDesktop, tokens: []string{"Windows"}},
	{name: "ChromeOS", kind: schema.DeviceKindDesktop, tokens: []string{"CrOS"}},
	{name: "macOS", kind: schema.DeviceKindDesktop, tokens: []string{"Macintosh"}},
	{name: "Linux", kind: schema.DeviceKindDesktop, tokens: []string{"Linux"}},
}

// Read returns what the user agent text names.
func Read(text string) Agent {
	browser, system := find(browsers, text), find(systems, text)

	return Agent{Browser: browser.name, System: system.name, Kind: system.kind}
}

func find(rules []rule, text string) rule {
	has := func(token string) bool { return strings.Contains(text, token) }
	lacks := func(token string) bool { return !has(token) }
	for _, rule := range rules {
		if slices.ContainsFunc(rule.tokens, has) && !slices.ContainsFunc(rule.with, lacks) {
			return rule
		}
	}

	return rule{}
}
