package i18n_test

import (
	"testing"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/langtest"
)

func TestALabelReadsInTheRequestsLanguage(t *testing.T) {
	words := langtest.Words{"Starts": "Bắt đầu", "Comment by :author": "Bình luận của :author", ":count checks failed": ":count mục chưa đạt"}
	for _, c := range []struct {
		label       i18n.Label
		english, vi string
	}{
		{i18n.LabelOf("Starts"), "Starts", "Bắt đầu"},
		{i18n.LabelOf("Ends"), "Ends", "Ends"},
		{i18n.LabelWith("Comment by :author", "author", "Lan"), "Comment by Lan", "Bình luận của Lan"},
		{i18n.LabelCount(1, ":count check failed", ":count checks failed"), "1 check failed", "1 mục chưa đạt"},
		{i18n.LabelCount(3, ":count check failed", ":count checks failed"), "3 checks failed", "3 mục chưa đạt"},
		{i18n.AttributeLabel("first_name"), "First name", "First name"},
	} {
		if got := c.label.English(); got != c.english {
			t.Errorf("the English is %q, not %q", got, c.english)
		}
		if got := c.label.Message(t.Context()); got != c.english {
			t.Errorf("outside an application the label reads %q, not %q", got, c.english)
		}
		if got := c.label.Message(words.In(t, "vi")); got != c.vi {
			t.Errorf("%q reads %q in vi, not %q", c.english, got, c.vi)
		}
	}
}
