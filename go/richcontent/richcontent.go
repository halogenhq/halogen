// Package richcontent keeps and renders the content of a rich editor: the
// HTML or TipTap JSON document that a save sanitizes to what the editor
// writes, the custom blocks, mentions and merge tags that it declares, and
// the HTML that a page shows of stored content.
package richcontent

import (
	"context"
	"encoding/json/jsontext"
	"fmt"
	"regexp"
	"slices"
	"strings"
	"sync"

	"github.com/microcosm-cc/bluemonday"

	"halogenhq.dev/halogen/internal/safeurl"
	"halogenhq.dev/halogen/schema"
)

// refusedSchemes are the schemes that run script or embed content, which no
// editor's links take.
var refusedSchemes = []string{"javascript", "vbscript", "data", "blob", "file"}

var schemePattern = regexp.MustCompile(`^[a-z][a-z0-9+.-]*$`)

// Block is a custom block as content holds it: the block that a rich
// editor inserts with a form, which the content stores by its ID and its
// config, and a page shows through its own HTML. A form's custom block
// implements it.
type Block interface {
	// BlockID is what the content stores as the block's type, unique among
	// an editor's blocks.
	BlockID() string
	// BlockLabel is what the custom blocks tool and the block's modal call
	// it.
	BlockLabel() string
	// BlockIcon is the icon beside its label in the custom blocks tool.
	BlockIcon() schema.Icon
	// Config returns config as the block writes it, or false when it
	// doesn't decode into the block.
	Config(config jsontext.Value) (jsontext.Value, bool)
	// Render returns the HTML of the block whose config is config, which
	// the application trusts.
	Render(ctx context.Context, config jsontext.Value) (string, error)
}

// Rules are what a sanitizer keeps beside an editor's own output: the
// names of its text colors, its links' other schemes, its custom blocks,
// whether it takes mentions, and its merge tags. Set them before the first
// sanitize, which reads them once.
type Rules struct {
	// Colors are the names of the text colors that a span keeps.
	Colors []string
	// Schemes are the URL schemes that a link takes beside http, https,
	// mailto and tel.
	Schemes []string
	// Blocks are the custom blocks that the content keeps.
	Blocks []Block
	// Mentions is whether the content keeps mentions.
	Mentions bool
	// MergeTags are the names of the merge tags that the content keeps.
	MergeTags []string
	// EveryMergeTag keeps every merge tag, as a renderer keeps them for its
	// values to replace.
	EveryMergeTag bool
	// Plugins are the plugins whose elements, nodes and marks the content
	// keeps.
	Plugins []Plugin

	once   sync.Once
	policy *bluemonday.Policy
}

// Plugin is a rich editor's plugin, whose TipTap extensions the renderer's
// registry holds under Name: the HTML elements, the JSON nodes and the JSON
// marks that they write, each with the attributes that the content keeps of
// it. A URL attribute, such as href, keeps only the URLs that the editor's
// links take, and a node's or a mark's attribute only a string, a number or
// a boolean:
//
//	var Callouts = richcontent.Plugin{
//		Name:     "callouts",
//		Elements: map[string][]string{"aside": {"data-tone"}},
//		Nodes:    map[string][]string{"callout": {"tone"}},
//	}
type Plugin struct {
	Name     string
	Elements map[string][]string
	Nodes    map[string][]string
	Marks    map[string][]string
}

// pluginAttributes returns the attributes of the plugins' node or mark of
// kind, by the plugins' allowed, and false when none writes it.
func (r *Rules) pluginAttributes(kind string, allowed func(Plugin) map[string][]string) ([]string, bool) {
	for _, plugin := range r.Plugins {
		if attributes, ok := allowed(plugin)[kind]; ok {
			return attributes, true
		}
	}

	return nil, false
}

// Block returns the custom block whose ID is id.
func (r *Rules) Block(id string) (Block, bool) {
	for _, block := range r.Blocks {
		if block.BlockID() == id {
			return block, true
		}
	}

	return nil, false
}

func (r *Rules) isMergeTag(name string) bool {
	return r.EveryMergeTag || slices.Contains(r.MergeTags, name)
}

// isLink reports whether link is relative, or has one of the schemes or the
// rules' own, as a browser parses it.
func (r *Rules) isLink(link string) bool {
	if safeurl.IsSafe(link) {
		return true
	}
	scheme, ok := safeurl.Scheme(link)

	return ok && slices.Contains(r.Schemes, scheme)
}

// CheckLinkProtocol returns the problem of a link protocol that an editor's
// links can't take: one that isn't a URL scheme, or one that runs script or
// embeds content, such as javascript.
func CheckLinkProtocol(scheme string) error {
	if !schemePattern.MatchString(scheme) || slices.Contains(refusedSchemes, scheme) {
		return fmt.Errorf("%q isn't a link protocol that a rich editor takes", scheme)
	}

	return nil
}

// TextColor is a color of a rich editor's text color tool: the key that the
// content stores in data-color, the tool's label, and the CSS color of the
// text in light mode and, unless Dark sets another, in dark mode.
type TextColor struct {
	name      string
	label     string
	color     string
	darkColor string
	problems  []error
}

// NewTextColor returns a color stored as name, such as "brand", labelled
// label, which colors the text color:
//
//	richcontent.NewTextColor("brand", "Brand", "#0369a1").Dark("#7dd3fc")
func NewTextColor(name, label, color string) *TextColor {
	c := &TextColor{name: name, label: label, color: color, darkColor: color}
	if name == "" || strings.Trim(name, "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789-_") != "" {
		c.problems = append(c.problems, fmt.Errorf("the text color %q needs a name of ASCII letters, digits, - and _", name))
	}
	c.problems = append(c.problems, checkColor(color))

	return c
}

// Dark sets the color of the text in dark mode.
func (c *TextColor) Dark(color string) *TextColor {
	c.darkColor = color
	c.problems = append(c.problems, checkColor(color))

	return c
}

// Name returns the key that the content stores.
func (c *TextColor) Name() string {
	return c.name
}

// Problems returns what is wrong with the color, nil when nothing is.
func (c *TextColor) Problems() []error {
	var problems []error
	for _, problem := range c.problems {
		if problem != nil {
			problems = append(problems, problem)
		}
	}

	return problems
}

// Schema returns the color as an editor's schema offers it.
func (c *TextColor) Schema() schema.TextColor {
	color := schema.TextColor{Name: c.name, Color: c.color, DarkColor: c.darkColor}
	if c.label != "" {
		color.Label = &c.label
	}

	return color
}

// css is the CSS color of the text in either mode, as the editor styles it.
func (c *TextColor) css() string {
	return "light-dark(" + c.color + ", " + c.darkColor + ")"
}

func checkColor(color string) error {
	if strings.TrimSpace(color) == "" || strings.ContainsAny(color, ";{}<>\"'") {
		return fmt.Errorf("%q isn't a CSS color: give one such as #0369a1 or oklch(0.5 0.1 240)", color)
	}

	return nil
}

// DefaultTextColors returns the colors that an editor's text color tool
// offers unless it sets others: Tailwind's red, orange, amber, green, teal,
// blue, violet and pink, at their 600 shades in light mode and 400 in dark
// mode, as Filament's, which the panel names in the user's language.
func DefaultTextColors() []*TextColor {
	var colors []*TextColor
	for _, c := range [][3]string{
		{"red", "#dc2626", "#f87171"},
		{"orange", "#ea580c", "#fb923c"},
		{"amber", "#d97706", "#fbbf24"},
		{"green", "#16a34a", "#4ade80"},
		{"teal", "#0d9488", "#2dd4bf"},
		{"blue", "#2563eb", "#60a5fa"},
		{"violet", "#7c3aed", "#a78bfa"},
		{"pink", "#db2777", "#f472b6"},
	} {
		colors = append(colors, &TextColor{name: c[0], color: c[1], darkColor: c[2]})
	}

	return colors
}
