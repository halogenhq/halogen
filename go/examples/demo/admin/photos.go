package admin

import (
	"cmp"

	medialibrary "github.com/halogenhq/halogen-media-library/go"
	spatie "github.com/spatie/laravel-medialibrary-go"

	"demo/models"
)

// PhotosCollection is a meetup's photos on the public disk, with the
// thumbnail that the lists and the meetup's page draw.
func PhotosCollection() spatie.Collection {
	return spatie.Collection{
		Name:             "photos",
		AcceptsMIMETypes: []string{"image/jpeg", "image/png", "image/webp"},
		Conversions: func(spatie.Media) []spatie.Conversion {
			return []spatie.Conversion{{Name: "thumb", Width: 320}}
		},
	}
}

// MediaLibrary is Spatie's package with the meetups' photos in the meetup's
// profile, which the plugin's own package gives way to, so that the Photos
// page's Regenerate conversions and media-library:regenerate know them, with
// their thumbnails made on the media queue, as in the Rust Forge. change
// adjusts the configuration after that.
func MediaLibrary(change ...func(*spatie.Config)) *spatie.Package {
	return spatie.New(append([]func(*spatie.Config){func(cfg *spatie.Config) {
		cfg.Profiles["meetup"] = spatie.StaticProfile{MediaCollections: []spatie.Collection{PhotosCollection()}}
		cfg.QueueName = cmp.Or(cfg.QueueName, "media")
	}}, change...)...)
}

// photoTexts are what the event page says with each photo. A photo often comes
// up on the night, so neither holds its save, and the editors describe the
// rest on the Photos page.
func photoTexts() []*medialibrary.MediaProperty {
	return []*medialibrary.MediaProperty{medialibrary.NewAlternativeText(), medialibrary.NewCredit()}
}

// meetupPhotos are the photos as a meetup's form, its page and its list read
// them: a dozen at most, in the organiser's order, each cropped as the
// announcement needs. A photo of another meetup's night may be one of them,
// copied.
func meetupPhotos() *medialibrary.MediaCollection[models.Meetup] {
	return medialibrary.NewMediaCollection[models.Meetup](PhotosCollection()).
		Preview("thumb").
		MaxFiles(12).
		Reorderable().
		ImageEditor().
		Properties(photoTexts()...).
		ExistingMedia()
}

// photosPlugin is the Photos page at the Events desk, after the topics,
// which lists both titles' meetup photos, as both titles share the meetups.
func photosPlugin() *medialibrary.Plugin[models.User] {
	return medialibrary.New[models.User]().
		NavigationGroup(deskEvents).
		NavigationLabel("Photos").
		Preview("thumb").
		Properties(photoTexts()...).
		AcrossTenants()
}
