package markdown

import (
	"bytes"
	"reflect"
	"slices"

	"github.com/yuin/goldmark"
	"github.com/yuin/goldmark/extension"
	"github.com/yuin/goldmark/parser"
	"github.com/yuin/goldmark/util"
)

// rawHTML is the parsers of raw HTML, a block's and an inline's.
var rawHTML = []reflect.Type{reflect.TypeOf(parser.NewHTMLBlockParser()), reflect.TypeOf(parser.NewRawHTMLParser())}

// messages renders a discussion's message, whose raw HTML no parser reads,
// so that it shows as the text it is.
var messages = goldmark.New(
	goldmark.WithParser(parser.NewParser(
		parser.WithBlockParsers(withoutRawHTML(parser.DefaultBlockParsers())...),
		parser.WithInlineParsers(withoutRawHTML(parser.DefaultInlineParsers())...),
		parser.WithParagraphTransformers(parser.DefaultParagraphTransformers()...),
	)),
	goldmark.WithExtensions(extension.Strikethrough, extension.Table, extension.TaskList),
)

// withoutRawHTML returns parsers without those of raw HTML.
func withoutRawHTML(parsers []util.PrioritizedValue) []util.PrioritizedValue {
	return slices.DeleteFunc(parsers, func(prioritized util.PrioritizedValue) bool {
		return slices.Contains(rawHTML, reflect.TypeOf(prioritized.Value))
	})
}

// Message renders source, a discussion's message, to sanitized HTML with
// GitHub's strikethrough, tables and task lists, where raw HTML shows as
// the text it is.
func Message(source string) string {
	var rendered bytes.Buffer
	if err := messages.Convert([]byte(source), &rendered); err != nil {
		// goldmark fails only on its writer's errors, which a buffer has none of.
		panic(err)
	}

	return Sanitize(rendered.String())
}
