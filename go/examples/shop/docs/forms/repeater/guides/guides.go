// Package guides holds the store's buying guides, whose tips and steps the
// page "Repeater" (docs/forms/repeater.md) repeats.
package guides

import (
	"time"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
)

// Guide is a buying guide on the store.
type Guide struct {
	model.Model

	ID        int64           `json:"id"`
	Title     string          `json:"title"`
	Tips      db.JSON[[]Tip]  `json:"tips"`
	Links     db.JSON[[]Link] `json:"links"`
	CreatedAt time.Time       `json:"created_at"`
	UpdatedAt time.Time       `json:"updated_at"`

	Steps []GuideStep `json:"steps,omitzero" model:"has_many"`
}

// GuideStep is a step of a guide, at its position.
type GuideStep struct {
	model.Model

	ID        int64     `json:"id"`
	GuideID   int64     `json:"guide_id"`
	Title     string    `json:"title"`
	Position  int32     `json:"position"`
	CreatedAt time.Time `json:"created_at"`
	UpdatedAt time.Time `json:"updated_at"`
}

//#region forms/repeater/9

// Tip is a short piece of advice in a buying guide.
type Tip struct {
	Text string `json:"text"`
}

// TipsForm writes the guide's tips, one input each.
func TipsForm(g *Guide) *form.Form {
	return form.New(
		form.NewRepeater(&g.Tips).Simple(func(t *Tip) form.Component {
			return form.NewTextInput(&t.Text).HiddenLabel().Required()
		}),
	)
}

//#endregion forms/repeater/9

//#region forms/repeater/7

// Link is a page that a guide sends its readers to.
type Link struct {
	Label  string `json:"label"`
	URL    string `json:"url"`
	NewTab bool   `json:"new_tab"`
}

// LinksForm writes the guide's links as the rows of a table.
func LinksForm(g *Guide) *form.Form {
	return form.New(
		form.NewRepeater(&g.Links).
			Schema(func(l *Link) []form.Component {
				return []form.Component{
					form.NewTextInput(&l.Label).Required(),
					form.NewTextInput(&l.URL).URL().Required(),
					form.NewToggle(&l.NewTab),
				}
			}).
			Table(
				form.NewTableColumn("Label"),
				form.NewTableColumn("Address"),
				form.NewTableColumn("New tab"),
			),
	)
}

//#endregion forms/repeater/7

// LinkColumnsForm sizes, aligns and marks the table's columns.
func LinkColumnsForm(g *Guide) *form.Form {
	return form.New(
		//#region forms/repeater/table-columns
		form.NewRepeater(&g.Links).
			Schema(func(l *Link) []form.Component {
				return []form.Component{
					form.NewTextInput(&l.Label).Required(),
					form.NewTextInput(&l.URL).URL().Required(),
					form.NewToggle(&l.NewTab),
				}
			}).
			Table(
				form.NewTableColumn("Label").MarkAsRequired().Width("10rem"),
				form.NewTableColumn("Address").HiddenHeaderLabel(),
				form.NewTableColumn("Open in another tab").
					WrapHeader().
					Alignment(schema.AlignmentCenter).
					Width("6rem"),
			),
		//#endregion forms/repeater/table-columns
	)
}

// StepsForm writes the guide's steps in their order.
func StepsForm(g *Guide) *form.Form {
	return form.New(
		//#region forms/repeater/order-column
		form.NewHasManyRepeater(&g.Steps).
			Schema(func(s *GuideStep) []form.Component {
				return []form.Component{form.NewTextInput(&s.Title).Required()}
			}).
			OrderColumn(func(s *GuideStep) *int32 { return &s.Position }),
		//#endregion forms/repeater/order-column
	)
}
