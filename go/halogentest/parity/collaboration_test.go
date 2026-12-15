package parity

import (
	"maps"
	"testing"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
)

func init() {
	maps.Copy(declarations, halogentest.Declarations{
		"v1/rich-editor-collaborative.json": richEditorCollaborative,
	})
}

func richEditorCollaborative(t testing.TB) []halogentest.Parts {
	collaborative := formOf(t, func(r *review) *form.Form {
		return form.New(form.NewRichEditor(&r.Content).
			ToolbarButtons(
				[]schema.RichEditorTool{schema.RichEditorToolBold, schema.RichEditorToolItalic},
				[]schema.RichEditorTool{schema.RichEditorToolUndo, schema.RichEditorToolRedo},
			).
			Collaborative())
	})

	return []halogentest.Parts{
		{Form: new(collaborative)},
	}
}
