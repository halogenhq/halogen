package markdown_test

import (
	"strings"
	"testing"

	"halogenhq.dev/halogen/internal/markdown"
)

func TestMarkdownRendersOnTheServerAndLosesWhatIsUnsafe(t *testing.T) {
	for source, want := range map[string]string{
		"Use **https**, as in [the guide](https://example.com/guide).": `Use <strong>https</strong>, as in <a href="https://example.com/guide" rel="noopener noreferrer nofollow">the guide</a>.`,
		"Read [the style guide](https://theforge.test/style).":         `Read <a href="https://theforge.test/style" rel="noopener noreferrer nofollow">the style guide</a>.`,
		"Starts with `https://`":                                       "Starts with <code>https://</code>",
		"Set on **import**":                                            "Set on <strong>import</strong>",
		"One.\n\nTwo.":                                                 "<p>One.</p>\n<p>Two.</p>",
		"~~Draft~~":                                                    "<del>Draft</del>",
	} {
		if got := markdown.HTML(source); got != want {
			t.Errorf("%q renders\n%s\nnot\n%s", source, got, want)
		}
	}

	hostile := markdown.HTML("[x](javascript:alert(1)) <script>alert(1)</script><img src=x onerror=alert(1)> <a href=\"/x\" rel=\"opener\">y</a>")
	for _, unsafe := range []string{"javascript:", "<script", "onerror", "opener\""} {
		if strings.Contains(hostile, unsafe) {
			t.Errorf("the hostile Markdown keeps %s: %s", unsafe, hostile)
		}
	}
}
