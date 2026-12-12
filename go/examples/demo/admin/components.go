package admin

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
}
