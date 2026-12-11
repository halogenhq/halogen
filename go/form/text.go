package form

import "strings"

// textCleaning is how a text field cleans its text before the form
// validates it: without the characters that it strips, and without the
// whitespace at its start and end unless it keeps it.
type textCleaning[F any] struct {
	self      F
	keepSpace bool
	strip     []string
}

// Trim removes the whitespace at the start and end of the text before the
// form validates it, which a text field does unless told otherwise, so this
// only undoes WithoutTrim.
func (c *textCleaning[F]) Trim() F {
	c.keepSpace = false

	return c.self
}

// WithoutTrim keeps the whitespace at the start and end of the text, which
// a text field trims unless told otherwise.
func (c *textCleaning[F]) WithoutTrim() F {
	c.keepSpace = true

	return c.self
}

// StripCharacters removes each of characters from the text before the form
// validates it, and before it trims, as in StripCharacters(",", " ") for a
// number typed with separators. Each call adds to the earlier ones.
func (c *textCleaning[F]) StripCharacters(characters ...string) F {
	c.strip = append(c.strip, characters...)

	return c.self
}

// cleaner returns what the field makes of a submitted value: a text without
// the characters it strips and, unless it keeps it or is a password's, the
// whitespace at its ends. A nullable column's text that nothing is left of
// is nil, as the browser sends an empty one.
func (c *textCleaning[F]) cleaner(nullable, password bool) func(value any) any {
	trim := !c.keepSpace && !password
	if !trim && len(c.strip) == 0 {
		return nil
	}
	strip := c.strip

	return func(value any) any {
		text, ok := value.(string)
		if !ok {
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
