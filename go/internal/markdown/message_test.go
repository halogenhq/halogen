package markdown

import (
	"strings"
	"testing"
)

func TestAMessagesScriptShowsAsText(t *testing.T) {
	rendered := Message("<script>alert(1)</script>")
	if strings.Contains(rendered, "<script") || !strings.Contains(rendered, "&lt;script&gt;alert(1)&lt;/script&gt;") {
		t.Errorf("the script renders %s", rendered)
	}
}

func TestAMessagesInlineHTMLShowsAsText(t *testing.T) {
	rendered := Message("Look <img src=x onerror=alert(1)> here")
	if strings.Contains(rendered, "<img") || !strings.Contains(rendered, "&lt;img") {
		t.Errorf("the image renders %s", rendered)
	}
}

func TestAMessagesJavaScriptLinkIsDropped(t *testing.T) {
	rendered := Message("[click](javascript:alert(1))")
	if strings.Contains(rendered, "javascript:") || !strings.Contains(rendered, "click") {
		t.Errorf("the link renders %s", rendered)
	}
}

func TestAMessagesMarkdownRenders(t *testing.T) {
	want := `<p><strong>Cut</strong> the <a href="https://example.com" rel="noopener noreferrer nofollow">intro</a>?</p>`
	if rendered := Message("**Cut** the [intro](https://example.com)?"); strings.TrimSpace(rendered) != want {
		t.Errorf("the message renders %s, not %s", rendered, want)
	}
}

func TestAMessageKeepsGitHubsTables(t *testing.T) {
	rendered := Message("- [x] cut the intro\n\n| a | b |\n|---|---|\n| 1 | 2 |")
	for _, want := range []string{"cut the intro", "<table>", "<td>1</td>"} {
		if !strings.Contains(rendered, want) {
			t.Errorf("the message renders %s, without %s", rendered, want)
		}
	}
}
