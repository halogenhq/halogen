package models

//#region forms/relationship-select/morph-to-select-carousel-model
import (
	"go.laravel.com/db"
	"go.laravel.com/model"
)

// Slide is a slide of the home page's carousel, which opens a product or a
// category.
type Slide struct {
	Heading    string `json:"heading"`
	TargetType string `json:"target_type"`
	TargetID   int64  `json:"target_id"`

	Target BannerTarget `json:"target,omitzero" model:"morph_to"`
}

// Carousel is the home page's carousel.
type Carousel struct {
	model.Model

	ID     int64            `json:"id"`
	Slides db.JSON[[]Slide] `json:"slides"`
}

//#endregion forms/relationship-select/morph-to-select-carousel-model
