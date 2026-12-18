package admin

import (
	"halogenhq.dev/halogen/i18n"

	"demo/admin/newsroom"
)

// MapPickerProps is what the MapPicker control receives besides its field's
// props, which resources/js/halogen/map-picker.schema.json describes.
type MapPickerProps struct {
	// Center is the point that the picker starts from, and goes back to, as
	// latitude and longitude.
	Center [2]float64 `json:"center"`
	Zoom   uint8      `json:"zoom"`
}

// LocationProps is what the LocationColumn and LocationEntry components
// receive besides their own props, which
// resources/js/halogen/location.schema.json describes.
type LocationProps struct {
	// Zoom is how close the map that the location links to is.
	Zoom uint8 `json:"zoom"`
	// OpenMap is the link to the map, whose :place the component fills
	// with the coordinates.
	OpenMap i18n.Label `json:"openMap"`
	// NoLocation is in place of the link when there is no location.
	NoLocation i18n.Label `json:"noLocation"`
}

// LocationAt returns the props of a link to the map at zoom, in the
// reader's words.
func LocationAt(zoom uint8) LocationProps {
	return LocationProps{Zoom: zoom, OpenMap: newsroom.Words.Label("places.open_map"), NoLocation: newsroom.Words.Label("places.none")}
}
