package richtext

import (
	"regexp"
	"slices"
)

// As conformance/vectors/merge-tags.json has it.
var textTag = regexp.MustCompile(`\{\{ *([^{}]*[^{} ]) *\}\}`)

// FillMergeTags returns text, plain text, with each {{ name }} that value
// knows replaced by what it returns. Any other stays as it was written.
func FillMergeTags(text string, value func(name string) (string, bool)) string {
	return textTag.ReplaceAllStringFunc(text, func(tag string) string {
		if filled, ok := value(textTag.FindStringSubmatch(tag)[1]); ok {
			return filled
		}
		return tag
	})
}

// UnknownMergeTag returns the first merge tag of text, plain text, that names
// leaves out.
func UnknownMergeTag(text string, names []string) (string, bool) {
	for _, tag := range textTag.FindAllStringSubmatch(text, -1) {
		if !slices.Contains(names, tag[1]) {
			return tag[1], true
		}
	}

	return "", false
}
