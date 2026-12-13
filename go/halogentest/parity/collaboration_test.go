package parity

import (
	"maps"
	"testing"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
)

func init() {
	maps.Copy(declarations, halogentest.Declarations{
		"forms/rich-editor-collaborative": richEditorCollaborative,
	})
}

func richEditorCollaborative(t testing.TB) []any {
	collaborative := formOf(t, func(r *review) *form.Form {
		return form.New(form.NewRichEditor(&r.Content).
			ToolbarButtons(
				[]schema.RichEditorTool{schema.RichEditorToolBold, schema.RichEditorToolItalic},
				[]schema.RichEditorTool{schema.RichEditorToolUndo, schema.RichEditorToolRedo},
			).
			Collaborative())
	})

	return []any{
		formCase("a collaborative editor", halogen.OperationEdit, collaborative, map[string]any{"content": "<p>Begin with the smallest change.</p>"},
			role("textbox", "Content"), roleNamed("button", "forms.fields.editor.bold")),
	}
}
