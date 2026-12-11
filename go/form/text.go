package form

import (
	"context"
	"strings"

	"halogenhq.dev/halogen/internal/bind"
)

// textCleaning is how a text field cleans its text before the form
// validates it: without the characters that it strips, and without the
// whitespace at its start and end unless it keeps it, as it says or else as
// the panel's FormDefaults do.
type textCleaning[F any] struct {
	self  F
	trim  *bool
	strip []string
}

// Trim removes the whitespace at the start and end of the text before the
// form validates it, which a text field does unless its panel's
// FormDefaults say WithoutTrim.
func (c *textCleaning[F]) Trim() F {
	c.trim = new(true)

	return c.self
}

// WithoutTrim keeps the whitespace at the start and end of the text,
// whatever the panel's FormDefaults say.
func (c *textCleaning[F]) WithoutTrim() F {
	c.trim = new(false)

	return c.self
}

// StripCharacters removes each of characters from the text before the form
// validates it, and before it trims, as in StripCharacters(",", " ") for a
// number typed with separators. Each call adds to the earlier ones.
func (c *textCleaning[F]) StripCharacters(characters ...string) F {
	c.strip = append(c.strip, characters...)

	return c.self
}

// cleaner returns what the field makes of a submitted text for the request
// on ctx: without the characters it strips and, when it trims, the
// whitespace at its ends, which a password's never loses. A nullable
// column's text that nothing is left of is nil, as the browser sends an
// empty one.
func (c *textCleaning[F]) cleaner(nullable, password bool) func(ctx context.Context, value any) any {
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
