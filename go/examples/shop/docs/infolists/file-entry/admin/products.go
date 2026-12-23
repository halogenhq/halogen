// Package admin holds the samples of docs/infolists/file-entry.md.
package admin

import (
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// ManualInfolist lists the product's manual.
func ManualInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		//#region infolists/file-entry/manual
		entries.NewFileEntry(&p.Manual).Disk("public"),
		//#endregion infolists/file-entry/manual
	)
}

// PhotosInfolist lists the product's photos as files.
func PhotosInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		//#region infolists/file-entry/list
		entries.NewFileEntry(&p.Images).Disk("public"),
		//#endregion infolists/file-entry/list
	)
}

// NamedManualInfolist lists the manual under the name its file had.
func NamedManualInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		//#region infolists/file-entry/file-names
		entries.NewFileEntry(&p.Manual).
			Disk("public").
			FileNames(&p.ManualName),
		//#endregion infolists/file-entry/file-names
	)
}

// BucketManualInfolist lists a public manual from a bucket.
func BucketManualInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		//#region infolists/file-entry/visibility
		entries.NewFileEntry(&p.Manual).
			Disk("s3").
			Visibility(schema.FileVisibilityPublic),
		//#endregion infolists/file-entry/visibility
	)
}
