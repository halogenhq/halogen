// Package richtext sanitizes a rich editor's content, HTML or a TipTap JSON
// document, to what the editor writes, and finds the images that it holds.
package richtext

import (
	"context"
	"encoding/json/jsontext"
	"fmt"
	"regexp"
	"slices"
	"sync"

	"github.com/microcosm-cc/bluemonday"

	"halogenhq.dev/halogen/internal/safeurl"
)

// They run script or embed content.
var refusedSchemes = []string{"javascript", "vbscript", "data", "blob", "file"}

var schemePattern = regexp.MustCompile(`^[a-z][a-z0-9+.-]*$`)

// Block is what the sanitizer and ReplaceNodes ask of a custom block, a
// richcontent.Block.
type Block interface {
	BlockID() string
	Config(config jsontext.Value) (jsontext.Value, bool)
	Render(ctx context.Context, config jsontext.Value) (string, error)
}

// Extension is what the sanitizer keeps of a richcontent.Extension.
type Extension struct {
	Name     string
	Elements map[string][]string
	Nodes    map[string][]string
	Marks    map[string][]string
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
	// Extensions are the extensions whose elements, nodes and marks the
	// content keeps.
	Extensions []Extension

	once   sync.Once
	policy *bluemonday.Policy
}

func (r *Rules) extensionAttributes(kind string, allowed func(Extension) map[string][]string) ([]string, bool) {
	for _, extension := range r.Extensions {
		if attributes, ok := allowed(extension)[kind]; ok {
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

// As a browser parses it.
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
