package models

//#region forms/relationship-select/morph-to-select-banner-model
import "go.laravel.com/model"

// BannerTarget is what a banner on the store's home page opens: a *Product
// or a *Category.
type BannerTarget interface{ bannerTarget() }

func (*Product) bannerTarget()  {}
func (*Category) bannerTarget() {}

// Banner is a picture on the store's home page.
type Banner struct {
	model.Model

	ID         int64  `json:"id"`
	Heading    string `json:"heading"`
	TargetType string `json:"target_type"`
	TargetID   int64  `json:"target_id"`

	Target BannerTarget `json:"target,omitzero" model:"morph_to"`
}

//#endregion forms/relationship-select/morph-to-select-banner-model
