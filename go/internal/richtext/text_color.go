package richtext

import "halogenhq.dev/halogen/schema"

// TextColorBinding is a richcontent.TextColor as an editor offers it.
type TextColorBinding func() (schema.TextColor, error)

// BindTextColor returns the color, or what is wrong with it.
func (b TextColorBinding) BindTextColor() (schema.TextColor, error) { return b() }
