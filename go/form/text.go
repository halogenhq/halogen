package form

import (
	"context"
	"strings"

	"halogenhq.dev/halogen/internal/bind"
)

type textCleaning[Self any] struct {
	self  Self
	trim  *bool
	strip []string
}

// Trim removes the whitespace at the start and end of the text before the
// form validates it, which a text field does unless its panel's
// FormDefaults say WithoutTrim.
func (c *textCleaning[Self]) Trim() Self {
	c.trim = new(true)

	return c.self
}

// WithoutTrim keeps the whitespace at the start and end of the text,
// whatever the panel's FormDefaults say.
func (c *textCleaning[Self]) WithoutTrim() Self {
	c.trim = new(false)

	return c.self
}

// StripCharacters removes each of characters from the text before the form
// validates it, and before it trims, as in StripCharacters(",", " ") for a
// number typed with separators. Each call adds to the earlier ones.
func (c *textCleaning[Self]) StripCharacters(characters ...string) Self {
	c.strip = append(c.strip, characters...)

	return c.self
}

// A password keeps the whitespace at its ends, and a nullable column's text that nothing is left of is nil.
func (c *textCleaning[Self]) cleaner(nullable, password bool) func(ctx context.Context, value any) any {
	if (password || (c.trim != nil && !*c.trim)) && len(c.strip) == 0 {
		return nil
	}
	strip, own := c.strip, c.trim

	return func(ctx context.Context, value any) any {
		text, ok := value.(string)
		if !ok {
			return value
		}
		trim := !password && (own == nil && !bind.FormDefaultsOf(ctx).WithoutTrim || own != nil && *own)
		if !trim && len(strip) == 0 {
			return value
		}
		for _, characters := range strip {
			text = strings.ReplaceAll(text, characters, "")
		}
		if trim {
			text = strings.TrimSpace(text)
		}
		if text == "" && nullable {
			return nil
		}

		return text
	}
}
