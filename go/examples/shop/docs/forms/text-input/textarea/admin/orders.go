// Package admin holds the textarea examples for Go Shop.
package admin

import (
	"context"

	"go.laravel.com/auth"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

func OrderNotes(o *models.Order) *form.Form {
	return form.New(
		//#region forms/text-input/textarea-1
		form.NewTextarea(&o.Notes),
		//#endregion forms/text-input/textarea-1
	)
}

//#region forms/text-input/textarea-3

// FiveLines builds the order form.
func FiveLines(o *models.Order) *form.Form {
	return form.New(
		form.NewTextarea(&o.Notes).Rows(5),
	)
}

//#endregion forms/text-input/textarea-3

//#region forms/text-input/textarea-4

// GrowingNotes builds the order form.
func GrowingNotes(o *models.Order) *form.Form {
	return form.New(
		form.NewTextarea(&o.Notes).Rows(2).Autosize(),
	)
}

//#endregion forms/text-input/textarea-4

//#region forms/text-input/textarea-5

// NarrowNotes builds the order form.
func NarrowNotes(o *models.Order) *form.Form {
	return form.New(
		form.NewTextarea(&o.Notes).Cols(40),
	)
}

//#endregion forms/text-input/textarea-5

//#region forms/text-input/textarea-6

// PackingNotes builds the order form.
func PackingNotes(o *models.Order) *form.Form {
	return form.New(
		form.NewTextarea(&o.Notes).Rows(12).WithoutGrammarly(),
	)
}

//#endregion forms/text-input/textarea-6

//#region forms/text-input/textarea-7

// TrimmedNotes builds the order form.
func TrimmedNotes(o *models.Order) *form.Form {
	return form.New(
		form.NewTextarea(&o.Notes).Trim(),
	)
}

//#endregion forms/text-input/textarea-7

//#region forms/text-input/textarea-8

// GiftMessage builds the order form.
func GiftMessage(o *models.Order) *form.Form {
	return form.New(
		form.NewTextarea(&o.Notes).WithoutTrim(),
	)
}

//#endregion forms/text-input/textarea-8

//#region forms/text-input/textarea-9

// CleanNotes builds the order form.
func CleanNotes(o *models.Order) *form.Form {
	return form.New(
		form.NewTextarea(&o.Notes).StripCharacters("\u200b"),
	)
}

//#endregion forms/text-input/textarea-9

//#region forms/text-input/textarea-10

type ListingInput struct {
	Summary       string `json:"summary"`
	SearchSnippet string `json:"search_snippet"`
}

func Snippet(in *ListingInput) []form.Component {
	return []form.Component{
		form.NewTextarea(&in.Summary),
		form.NewTextarea(&in.SearchSnippet).DeriveFrom(&in.Summary, schema.DeriveTransformTrim),
	}
}

//#endregion forms/text-input/textarea-10

//#region forms/text-input/textarea-11

// Reception builds the order form.
func Reception(o *models.Order) *form.Form {
	return form.New(
		form.NewTextarea(&o.Notes).Default("Leave at the front desk."),
	)
}

//#endregion forms/text-input/textarea-11

//#region forms/text-input/textarea-12

// PhoneOrder builds the order form.
func PhoneOrder(o *models.Order) *form.Form {
	return form.New(
		form.NewTextarea(&o.Notes).DefaultFunc(func(ctx context.Context) (string, error) {
			return "Taken by " + auth.User[models.User](ctx).Name + " by phone.", nil
		}),
	)
}

//#endregion forms/text-input/textarea-12
