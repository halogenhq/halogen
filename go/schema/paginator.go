package schema

// CursorPaginator is a page of records by cursor, in the shape of Laravel's cursor paginator, which
// a table with cursor pagination sends.
type CursorPaginator struct {
	// Data is the page's records.
	Data        []ResourceRecord `json:"data"`
	Path        string           `json:"path"`
	PerPage     int64            `json:"per_page"`
	NextCursor  *string          `json:"next_cursor"`
	NextPageURL *string          `json:"next_page_url"`
	PrevCursor  *string          `json:"prev_cursor"`
	PrevPageURL *string          `json:"prev_page_url"`
}

// Paginator is a numbered page of records with the total, in the shape of Laravel's length-aware
// paginator.
type Paginator struct {
	CurrentPage int64 `json:"current_page"`
	// Data is the page's records.
	Data         []ResourceRecord `json:"data"`
	FirstPageURL string           `json:"first_page_url"`
	// From is the position of the page's first item, `null` on an empty page.
	From        *int64          `json:"from"`
	LastPage    int64           `json:"last_page"`
	LastPageURL string          `json:"last_page_url"`
	Links       []PaginatorLink `json:"links"`
	NextPageURL *string         `json:"next_page_url"`
	Path        string          `json:"path"`
	PerPage     int64           `json:"per_page"`
	PrevPageURL *string         `json:"prev_page_url"`
	// To is the position of the page's last item, `null` on an empty page.
	To    *int64 `json:"to"`
	Total int64  `json:"total"`
}

// SelectOptionPaginator is a page of a relationship select's options with their total, in the shape
// of Laravel's length-aware paginator, which the select's field-options endpoint answers for
// `?page=`.
type SelectOptionPaginator struct {
	CurrentPage int64 `json:"current_page"`
	// Data is the page's options.
	Data         []SelectOption `json:"data"`
	FirstPageURL string         `json:"first_page_url"`
	// From is the position of the page's first option, `null` on an empty page.
	From        *int64          `json:"from"`
	LastPage    int64           `json:"last_page"`
	LastPageURL string          `json:"last_page_url"`
	Links       []PaginatorLink `json:"links"`
	NextPageURL *string         `json:"next_page_url"`
	Path        string          `json:"path"`
	PerPage     int64           `json:"per_page"`
	PrevPageURL *string         `json:"prev_page_url"`
	// To is the position of the page's last option, `null` on an empty page.
	To    *int64 `json:"to"`
	Total int64  `json:"total"`
}

// PaginatorLink is an entry of a numbered paginator's `links`: the previous page, a page or the
// next page, with its `page`, or a gap between two runs of pages, labelled `...`, with no `page`.
type PaginatorLink struct {
	// URL is the page's URL, `null` for a gap and for a previous or next page that doesn't exist.
	URL *string `json:"url"`
	// Label is the link's text: the page's number, `...` for a gap, or the previous and next pages'
	// words.
	Label string `json:"label"`
	// Page is the page's number, `null` for a previous or next page that doesn't exist. A gap has
	// none.
	Page Nullable[int64] `json:"page,omitzero"`
	// Active is whether it is the current page.
	Active bool `json:"active"`
}

// SimplePaginator is a numbered page of records without the total, in the shape of Laravel's simple
// paginator, which a table with simple pagination sends. The page that Halogen builds itself, for
// the activity log, a schema page's table and a resource over a store, has the same shape without
// the paginator's own URLs (`path`, `first_page_url` and `current_page_url`), its links being
// relative.
type SimplePaginator struct {
	CurrentPage int64 `json:"current_page"`
	// CurrentPageURL is the paginator's own URL, which a page that Halogen builds leaves out.
	CurrentPageURL *string `json:"current_page_url,omitzero"`
	// Data is the page's records.
	Data []ResourceRecord `json:"data"`
	// FirstPageURL is the paginator's own URL, which a page that Halogen builds leaves out.
	FirstPageURL *string `json:"first_page_url,omitzero"`
	From         *int64  `json:"from"`
	NextPageURL  *string `json:"next_page_url"`
	// Path is the paginator's own URL, which a page that Halogen builds leaves out.
	Path        *string `json:"path,omitzero"`
	PerPage     int64   `json:"per_page"`
	PrevPageURL *string `json:"prev_page_url"`
	To          *int64  `json:"to"`
}
