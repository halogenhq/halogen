package admin

//#region forms/rich-editor/13
import (
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
)

// CustomerTags are what the shop fills in for each customer an email goes
// to.
var CustomerTags = []schema.MergeTag{
	{Name: "first_name", Label: "First name"},
	{Name: "order_number", Label: "Order number"},
}

// OrderEmail is an email to the customer of an order, written in the panel.
type OrderEmail struct {
	Subject string `json:"subject"`
	Message string `json:"message"`
}

// OrderEmailFields asks for the email's subject and its message, in an
// action's modal.
func OrderEmailFields(e *OrderEmail) []form.Component {
	return []form.Component{
		form.NewTextInput(&e.Subject).Required().MaxLength(150),
		form.NewRichEditor(&e.Message).
			ToolbarButtons(
				[]schema.RichEditorTool{schema.RichEditorToolBold, schema.RichEditorToolItalic, schema.RichEditorToolLink},
				[]schema.RichEditorTool{schema.RichEditorToolMergeTags},
			).
			MergeTags(CustomerTags...),
	}
}

//#endregion forms/rich-editor/13
