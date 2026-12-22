package models

import (
	"time"

	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"

	"halogenhq.dev/halogen/schema"
)

// Amenity is what a venue offers the meetups held there.
type Amenity string

// The amenities of a venue.
const (
	AmenityWifi           Amenity = "wifi"
	AmenityStepFreeAccess Amenity = "step_free_access"
	AmenityProjector      Amenity = "projector"
	AmenityParking        Amenity = "parking"
)

// Amenities are the amenities in the order the venue form offers them.
var Amenities = []Amenity{AmenityWifi, AmenityStepFreeAccess, AmenityProjector, AmenityParking}

// Label names the amenity in the staff member's language.
func (a Amenity) Label() string {
	switch a {
	case AmenityWifi:
		return "Wi-Fi"
	case AmenityStepFreeAccess:
		return "Step-free access"
	case AmenityProjector:
		return "Projector"
	case AmenityParking:
		return "Parking"
	}

	return string(a)
}

// Icon is the icon that the organisers know the amenity by.
func (a Amenity) Icon() schema.Icon {
	switch a {
	case AmenityWifi:
		return schema.IconWifi
	case AmenityStepFreeAccess:
		return schema.IconPersonWheelchair
	case AmenityProjector:
		return schema.IconProjector
	case AmenityParking:
		return schema.IconCar
	}

	return ""
}

// Location is where a venue is on the map.
type Location struct {
	Lat float64 `json:"lat"`
	Lng float64 `json:"lng"`
}

// Rules refuse half a point, whose other coordinate would read as 0.
func (l *Location) Rules() validation.Rules {
	return validation.For(l,
		rule.Field(&l.Lat, rule.Required),
		rule.Field(&l.Lng, rule.Required),
	)
}

// Venue is a place where the magazine holds its meetups, in Vietnam or
// Singapore.
type Venue struct {
	model.Model

	ID   int64  `json:"id"`
	Name string `json:"name"`
	// Address is the street address.
	Address string `json:"address"`
	City    string `json:"city"`
	// CountryCode is ISO 3166 alpha-2: VN, SG or TH.
	CountryCode string  `json:"country_code"`
	PostalCode  *string `json:"postal_code"`
	Phone       *string `json:"phone"`
	Website     *string `json:"website"`
	// Capacity is how many people the room holds.
	Capacity  int32              `json:"capacity"`
	Amenities db.JSON[[]Amenity] `json:"amenities" db:",default"`
	// Details is what organisers need on the night, such as the door code,
	// the Wi-Fi network and a contact, in the order that they need them.
	Details db.JSON[[][2]string] `json:"details" db:",default"`
	// Photos are the paths of the venue's photos on the public disk, the
	// first leading.
	Photos    db.JSON[[]string]  `json:"photos" db:",default"`
	Location  *db.JSON[Location] `json:"location"`
	CreatedAt time.Time          `json:"created_at"`
	UpdatedAt time.Time          `json:"updated_at"`

	Meetups []Meetup `json:"meetups,omitzero" model:"has_many"`
	// MeetupsCount is how many meetups the venue has hosted or will host,
	// when a query counts them.
	MeetupsCount *int64 `json:"meetups_count,omitzero" model:"count"`
}
