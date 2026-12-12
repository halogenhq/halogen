package table

// WithoutSearchFolding searches the column for its exact text, telling case
// and accents apart, as for paths and codes, where the search ignores them
// by default, so that "pho" finds "Phở". A column that isn't text keeps the
// panel from booting.
func (c *TextColumn) WithoutSearchFolding() *TextColumn {
	c.exact = true

	return c
}
