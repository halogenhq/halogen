package medialibrary

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"maps"
	"math"
	"reflect"
	"slices"
	"strings"
	"unicode/utf8"

	"github.com/google/uuid"
	spatie "github.com/spatie/laravel-medialibrary-go"
	laravel "go.laravel.com"
	"go.laravel.com/lang"
	"go.laravel.com/storage"
	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/schema"
)

const mediaUploadComponent = "MediaUpload"

// NewMediaUpload returns the field of collection's media over field, a
// pointer to a field of the probe that no column holds, tagged db:"-" with a
// json name, a custom element of the plugin's module: it uploads files
// through the panel's upload route, and reorders, renames, describes, crops
// and deletes the media. Its props and its uploads' rules come from the
// collection, and it has every setter of a field:
//
//	medialibrary.NewMediaUpload(&m.Photos, photos).Label("Photos")
func NewMediaUpload[M any](field *[]MediaItem, collection *MediaCollection[M]) *form.CustomField {
	upload := form.NewRelatedCustomField[M](field, mediaUploadComponent, collection).
		Props(collection.props(mediaTexts{properties: collection.properties})).
		Uploads(collection.rules())
	// Whether the user may choose, and the panel's content languages, come with
	// each request.
	if collection.existing || len(collection.properties) > 0 {
		upload.PropsFunc(func(ctx context.Context) (any, error) {
			texts, err := collection.texts(ctx)
			if err != nil {
				return nil, err
			}
			props := collection.props(texts)
			props.Existing, err = collection.mayChoose(ctx)
			return props, err
		})
	}
	// A rule of the field, so that the panel names the field by its label.
	if limit := collection.limit(); limit > 0 {
		upload.Rules(rule.Max(limit)).ValidationMessage(form.RuleKindMaxItems, holdsAtMost(limit))
	}

	return upload
}

// holdsAtMost words the collection's limit of limit media, kept and new
// together.
func holdsAtMost(limit int) i18n.Label {
	if limit == 1 {
		return i18n.LabelOf("The :attribute field holds at most one file.")
	}

	return i18n.LabelWith("The :attribute field holds at most :count files.", "count", limit)
}

// MediaUploadProps is what the MediaUpload element receives as props, which
// resources/js/halogen/media-upload.schema.json describes.
type MediaUploadProps struct {
	// Collection is the collection's name.
	Collection string `json:"collection"`
	// MaxFiles is how many media the collection holds at most, kept and new
	// together.
	MaxFiles *int `json:"maxFiles"`
	// AcceptedFileTypes are the MIME types that the collection takes, any
	// when empty.
	AcceptedFileTypes []string `json:"acceptedFileTypes"`
	// MaxSize is the largest file, in kilobytes.
	MaxSize *int64 `json:"maxSize"`
	// Image is whether the field draws its media as previews.
	Image bool `json:"image"`
	// Preview is the conversion that previews a kept media once it exists.
	Preview *string `json:"preview"`
	// Reorderable is whether the user reorders the media.
	Reorderable bool `json:"reorderable"`
	// Editable is whether the image editor crops an image.
	Editable bool `json:"editable"`
	// Existing is whether the user may choose among the files of every
	// record.
	Existing bool `json:"existing"`
	// Properties are the texts that the user gives each media, in their
	// order.
	Properties []MediaPropertyProps `json:"properties"`
	// Languages are the languages of a text that has several, the main one
	// first.
	Languages []MediaLanguage `json:"languages"`
	// Labels are the field's words.
	Labels MediaUploadLabels `json:"labels"`
}

// MediaUploadLabels are the words that the MediaUpload element shows, labels
// that encode in each request's locale. The element fills :name, :size,
// :position, :count and :property, and picks the form of the count of TooMany,
// ExistingNewest and ExistingTooMany, whose forms a | separates.
type MediaUploadLabels struct {
	Drop        i18n.Label `json:"drop"`
	Browse      i18n.Label `json:"browse"`
	MaxSize     i18n.Label `json:"maxSize"`
	MaxFiles    i18n.Label `json:"maxFiles"`
	Rename      i18n.Label `json:"rename"`
	Uploading   i18n.Label `json:"uploading"`
	Remove      i18n.Label `json:"remove"`
	MoveUp      i18n.Label `json:"moveUp"`
	MoveDown    i18n.Label `json:"moveDown"`
	Crop        i18n.Label `json:"crop"`
	Cropped     i18n.Label `json:"cropped"`
	CropHelp    i18n.Label `json:"cropHelp"`
	CropLeft    i18n.Label `json:"cropLeft"`
	CropTop     i18n.Label `json:"cropTop"`
	CropWidth   i18n.Label `json:"cropWidth"`
	CropHeight  i18n.Label `json:"cropHeight"`
	CropApply   i18n.Label `json:"cropApply"`
	CropRemove  i18n.Label `json:"cropRemove"`
	Close       i18n.Label `json:"close"`
	CropCancel  i18n.Label `json:"cropCancel"`
	CropLoading i18n.Label `json:"cropLoading"`
	CropFailed  i18n.Label `json:"cropFailed"`
	TooLarge    i18n.Label `json:"tooLarge"`
	WrongType   i18n.Label `json:"wrongType"`
	TooMany     i18n.Label `json:"tooMany"`
	Failed      i18n.Label `json:"failed"`
	Uploaded    i18n.Label `json:"uploaded"`
	Removed     i18n.Label `json:"removed"`
	Moved       i18n.Label `json:"moved"`

	Existing        i18n.Label `json:"existing"`
	ExistingSearch  i18n.Label `json:"existingSearch"`
	ExistingFound   i18n.Label `json:"existingFound"`
	ExistingNewest  i18n.Label `json:"existingNewest"`
	ExistingTooMany i18n.Label `json:"existingTooMany"`
	ExistingNone    i18n.Label `json:"existingNone"`
	ExistingFailed  i18n.Label `json:"existingFailed"`
	ExistingChosen  i18n.Label `json:"existingChosen"`
	ExistingAdd     i18n.Label `json:"existingAdd"`
	ExistingCancel  i18n.Label `json:"existingCancel"`
	ExistingAdded   i18n.Label `json:"existingAdded"`

	Decorative        i18n.Label `json:"decorative"`
	DecorativeHelp    i18n.Label `json:"decorativeHelp"`
	NotEditable       i18n.Label `json:"notEditable"`
	Details           i18n.Label `json:"details"`
	DetailsPlace      i18n.Label `json:"detailsPlace"`
	DetailsPrevious   i18n.Label `json:"detailsPrevious"`
	DetailsNext       i18n.Label `json:"detailsNext"`
	DetailsDone       i18n.Label `json:"detailsDone"`
	DetailsCancel     i18n.Label `json:"detailsCancel"`
	DetailsName       i18n.Label `json:"detailsName"`
	DetailsForAll     i18n.Label `json:"detailsForAll"`
	DetailsUsedForAll i18n.Label `json:"detailsUsedForAll"`
	NoAlternativeText i18n.Label `json:"noAlternativeText"`
	TextMissing       i18n.Label `json:"textMissing"`
}

// mediaUploadLabels returns the plugin's words, for a collection of one
// file when single.
func mediaUploadLabels(single bool) MediaUploadLabels {
	drop, maxSize, existing := "Drop files here, or", "up to :size each", "Choose existing files"
	if single {
		drop, maxSize, existing = "Drop a file here, or", "up to :size", "Choose an existing file"
	}

	return MediaUploadLabels{
		Drop:        i18n.LabelOf(drop),
		Browse:      i18n.LabelOf("browse"),
		MaxSize:     i18n.LabelOf(maxSize),
		MaxFiles:    i18n.LabelOf("up to :count files"),
		Rename:      i18n.LabelOf("Name of :name"),
		Uploading:   i18n.LabelOf("Uploading :name"),
		Remove:      i18n.LabelOf("Remove :name"),
		MoveUp:      i18n.LabelOf("Move :name up"),
		MoveDown:    i18n.LabelOf("Move :name down"),
		Crop:        i18n.LabelOf("Crop :name"),
		Cropped:     i18n.LabelOf("Cropped"),
		CropHelp:    i18n.LabelOf("Drag the selection or its corners, or give its place in pixels of the original."),
		CropLeft:    i18n.LabelOf("Left"),
		CropTop:     i18n.LabelOf("Top"),
		CropWidth:   i18n.LabelOf("Width"),
		CropHeight:  i18n.LabelOf("Height"),
		CropApply:   i18n.LabelOf("Apply"),
		CropRemove:  i18n.LabelOf("Remove the crop"),
		Close:       i18n.LabelOf("Close"),
		CropCancel:  i18n.LabelOf("Cancel"),
		CropLoading: i18n.LabelOf("Loading the image"),
		CropFailed:  i18n.LabelOf("The image couldn't be read."),
		TooLarge:    i18n.LabelOf("The file is larger than :size."),
		WrongType:   i18n.LabelOf("The collection doesn't take this type of file."),
		TooMany:     i18n.LabelOf("The collection holds up to :count file.|The collection holds up to :count files."),
		Failed:      i18n.LabelOf("The file couldn't be uploaded."),
		Uploaded:    i18n.LabelOf(":name uploaded."),
		Removed:     i18n.LabelOf(":name removed."),
		Moved:       i18n.LabelOf(":name moved to place :position of :count."),

		Existing:        i18n.LabelOf(existing),
		ExistingSearch:  i18n.LabelOf("Search by name"),
		ExistingFound:   i18n.LabelOf("Files found: :count"),
		ExistingNewest:  i18n.LabelOf("The newest :count file. Search for older ones.|The newest :count files. Search for older ones."),
		ExistingTooMany: i18n.LabelOf("Choose up to :count file.|Choose up to :count files."),
		ExistingNone:    i18n.LabelOf("No files match."),
		ExistingFailed:  i18n.LabelOf("The files couldn't be loaded."),
		ExistingChosen:  i18n.LabelOf("Chosen: :count"),
		ExistingAdd:     i18n.LabelOf("Add"),
		ExistingCancel:  i18n.LabelOf("Cancel"),
		ExistingAdded:   i18n.LabelOf(":name added."),

		Decorative:        i18n.LabelOf("Decorative image"),
		DecorativeHelp:    i18n.LabelOf("A screen reader skips it."),
		NotEditable:       i18n.LabelOf("The application keeps this text in another form, so it can't be edited here."),
		Details:           i18n.LabelOf("Edit details of :name"),
		DetailsPlace:      i18n.LabelOf(":name, file :position of :count"),
		DetailsPrevious:   i18n.LabelOf("Previous"),
		DetailsNext:       i18n.LabelOf("Next"),
		DetailsDone:       i18n.LabelOf("Done"),
		DetailsCancel:     i18n.LabelOf("Cancel"),
		DetailsName:       i18n.LabelOf("Name"),
		DetailsForAll:     i18n.LabelOf("Use for all :count files"),
		DetailsUsedForAll: i18n.LabelOf(":property used for all :count files."),
		NoAlternativeText: i18n.LabelOf("No alternative text"),
		TextMissing:       i18n.LabelOf(":property is missing"),
	}
}

// MediaItem is an item of a MediaUpload field's value: a media that the
// collection keeps, by its UUID, a file that it adds, by its upload's token,
// or a file that it copies, by the UUID of its media. A save reads a kept
// media's UUID, name, crop and texts, and ignores what the field loads for
// showing it.
type MediaItem struct {
	// UUID is Spatie's UUID of a kept media.
	UUID string `json:"uuid,omitzero"`
	// Upload is the token that the panel's upload route answered for a new
	// file.
	Upload string `json:"upload,omitzero"`
	// Existing is the UUID of a media of any record, whose file the save
	// copies.
	Existing string `json:"existing,omitzero"`
	// Name is the media's name, which the user may change, at first the
	// file's own.
	Name string `json:"name"`
	// FileName is the name of a kept media's file.
	FileName string `json:"fileName,omitzero"`
	// MIMEType is a kept media's MIME type.
	MIMEType string `json:"mimeType,omitzero"`
	// Size is the size of a kept media's file, in bytes.
	Size *int64 `json:"size,omitzero"`
	// URL is what previews a kept media: the field's conversion once it
	// exists, else the original for an image that the browser draws.
	URL *string `json:"url,omitzero"`
	// Original is a kept media's original, for an image that the browser
	// draws, which the image editor crops.
	Original *string `json:"original,omitzero"`
	// Crop is the part of the image that its conversions show.
	Crop *Crop `json:"crop,omitzero"`
	// Properties are the media's texts by their keys, each a string, or a map
	// of them by the tags of the content languages. One that a write leaves
	// out stays, and null removes one.
	Properties map[string]any `json:"properties,omitzero"`
	// Decorative is whether the image needs no alternative text.
	Decorative *bool `json:"decorative,omitzero"`
}

func (i MediaItem) sent() sentTexts {
	return sentTexts{i.Properties, i.Decorative}
}

// IsNew reports whether the item is a file that the collection adds, an
// upload or a copy.
func (i MediaItem) IsNew() bool {
	return i.Upload != "" || i.Existing != ""
}

// NamedImage is what an image column or entry shows of the item: its
// alternative text, or else its name, with its caption and its credit.
func (i MediaItem) NamedImage(ctx context.Context) schema.NamedImage {
	name, caption := shown(ctx, i.Name, i.Properties, i.Decorative)

	return schema.NamedImage{Name: name, Caption: caption, URL: i.URL}
}

// UnmarshalJSONFrom reads an item that is either a kept media, with what the
// field loads for showing it, or a new file, with its name, crop and texts.
func (i *MediaItem) UnmarshalJSONFrom(dec *jsontext.Decoder) error {
	type item MediaItem
	var read item
	if err := json.UnmarshalDecode(dec, &read, json.RejectUnknownMembers(true)); err != nil {
		return err
	}
	shown := read.FileName != "" || read.MIMEType != "" || read.Size != nil || read.URL != nil || read.Original != nil
	named := 0
	for _, by := range []string{read.UUID, read.Upload, read.Existing} {
		if by != "" {
			named++
		}
	}
	if named != 1 || read.UUID == "" && shown {
		return errors.New("medialibrary: a media is a kept one, by its uuid, or a new file, by its upload or by the uuid of an existing one")
	}
	*i = MediaItem(read)

	return nil
}

// Crop is the part of an image that its conversions show, in pixels of the
// original, which Spatie keeps as the media's own manual-crop of every
// conversion.
type Crop struct {
	X      uint32 `json:"x"`
	Y      uint32 `json:"y"`
	Width  uint32 `json:"width"`
	Height uint32 `json:"height"`
}

// The existing files that one save copies.
const mostCopied = 500

// Spatie's key for the manipulations of every conversion of a media, and its
// crop by pixels of the original, whose arguments are width, height, x and y.
const (
	everyConversion = "*"
	manualCrop      = "manual-crop"
	longestName     = 255
)

func cropOf(m spatie.Media) *Crop {
	for _, manipulation := range m.Manipulations[everyConversion] {
		if manipulation.Operation != manualCrop || len(manipulation.Arguments) != 4 {
			continue
		}
		var pixels [4]uint32
		for at, argument := range manipulation.Arguments {
			if argument < 0 || argument > math.MaxUint32 || argument != math.Trunc(argument) {
				return nil
			}
			pixels[at] = uint32(argument)
		}

		return &Crop{Width: pixels[0], Height: pixels[1], X: pixels[2], Y: pixels[3]}
	}

	return nil
}

func (c Crop) manipulation() spatie.Manipulation {
	return spatie.Manipulation{Operation: manualCrop, Arguments: []float64{float64(c.Width), float64(c.Height), float64(c.X), float64(c.Y)}}
}

func sameCrop(a, b *Crop) bool {
	return a == nil && b == nil || a != nil && b != nil && *a == *b
}

// The engine runs a check, a version and a copy through these interfaces
// alone, so a method whose signature drifts would stop running unnoticed.
var (
	_ form.RelatedChecker[struct{}, []MediaItem] = (*MediaCollection[struct{}])(nil)
	_ form.RelatedVersioner[[]MediaItem]         = (*MediaCollection[struct{}])(nil)
	_ form.RelatedReplicator[struct{}]           = (*MediaCollection[struct{}])(nil)
	_ form.RelatedSearcher                       = (*MediaCollection[struct{}])(nil)
)

// Load returns the media of each of records in their order, with what the
// field shows of them.
func (c *MediaCollection[M]) Load(ctx context.Context, records []*M) ([][]MediaItem, error) {
	found, err := mediaOf(ctx, records, c.name())
	if err != nil {
		return nil, err
	}
	texts, err := c.texts(ctx)
	if err != nil {
		return nil, err
	}
	links := newLinks(ctx, c.visibility)
	values := make([][]MediaItem, len(found))
	for at, media := range found {
		items := make([]MediaItem, 0, len(media))
		for _, m := range media {
			url, err := links.preview(ctx, m, c.preview)
			if err != nil {
				return nil, err
			}
			original, err := links.original(ctx, m)
			if err != nil {
				return nil, err
			}
			properties, decorative := texts.of(m.CustomProperties, m.MIMEType)
			items = append(items, MediaItem{
				UUID: m.UUID, Name: m.Name, FileName: m.FileName, MIMEType: m.MIMEType, Size: &m.Size,
				URL: url, Original: original, Crop: cropOf(m), Properties: properties, Decorative: decorative,
			})
		}
		values[at] = items
	}

	return values, nil
}

// Check refuses each item at its place, as photos.1, that the save can't
// write: a blank or long name, an empty crop, a UUID that names none of
// record's media in the collection, as any does on a create, or names one
// twice, an upload that isn't there, an existing file that the user may not
// choose, chose twice or that the collection doesn't take, and a text that is
// missing, too long or in another shape. More than 500 existing files are
// refused as a whole, before it reads any.
func (c *MediaCollection[M]) Check(ctx context.Context, record *M, items []MediaItem, check *form.Check) error {
	var invalid validation.Errors
	existing := 0
	for _, item := range items {
		if item.Existing != "" {
			existing++
		}
	}
	if existing > mostCopied {
		invalid.Add(check.Field, lang.Get(ctx, "Choose at most :count existing files.", "count", mostCopied))
		return inputError(invalid)
	}
	texts, err := c.texts(ctx)
	if err != nil {
		return err
	}
	owned, err := c.owned(ctx, record, items)
	if err != nil {
		return err
	}
	sources, err := c.sources(ctx, items)
	if err != nil {
		return err
	}
	kept, chosen := map[string]bool{}, map[string]bool{}
	for place, item := range items {
		at := fmt.Sprintf("%s.%d", check.Field, place)
		if problem := itemProblem(ctx, item); problem != "" {
			invalid.Add(at, problem)
			continue
		}
		if item.Existing != "" {
			id := canonical(item.Existing)
			source, found := sources[id]
			problem := c.refusal(ctx, source, found)
			if chosen[id] {
				problem = lang.Get(ctx, "The file is chosen twice.")
			}
			if problem == "" {
				problem = textProblem(ctx, texts, source, item)
			}
			if problem != "" {
				invalid.Add(at, problem)
			}
			chosen[id] = true
			continue
		}
		if item.Upload != "" {
			upload, err := check.Upload(ctx, item.Upload)
			if err != nil {
				return err
			}
			if upload == nil {
				invalid.Add(at, lang.Get(ctx, "The file's upload is gone. Upload it again."))
				continue
			}
			if texts.isEmpty() {
				continue
			}
			mimeType, err := mimeTypeOf(ctx, upload)
			if err != nil {
				return err
			}
			if problem := texts.problem(ctx, nil, mimeType, item.sent(), strings.TrimSpace(item.Name)); problem != "" {
				invalid.Add(at, problem)
			}
			continue
		}
		id := canonical(item.UUID)
		m, found := owned[id]
		if !found || kept[id] {
			invalid.Add(at, lang.Get(ctx, "The media isn't one of this record's collection."))
			continue
		}
		kept[id] = true
		if problem := textProblem(ctx, texts, m, item); problem != "" {
			invalid.Add(at, problem)
		}
	}

	return inputError(invalid)
}

// Version returns what of items versions the edit page: each media's UUID,
// name, crop and texts, in their order, without the links that each read
// signs again.
func (c *MediaCollection[M]) Version(items []MediaItem) any {
	versioned := make([]MediaItem, len(items))
	for at, item := range items {
		versioned[at] = MediaItem{
			UUID: item.UUID, Upload: item.Upload, Existing: item.Existing, Name: item.Name, Crop: item.Crop,
			Properties: item.Properties, Decorative: item.Decorative,
		}
	}

	return versioned
}

// Save keeps the media that items name in their order, renames, describes and
// crops them, adds the uploads, copies the existing files and deletes the
// collection's other media.
func (c *MediaCollection[M]) Save(ctx context.Context, record *M, items []MediaItem, save *form.Save) (*form.Change, error) {
	library := spatie.From(ctx)
	owner, err := spatie.OwnerOf(record)
	if err != nil {
		return nil, err
	}
	existing, err := library.GetMedia(ctx, owner, c.name())
	if err != nil {
		return nil, err
	}
	// Checked again, since another save may change the record's media after
	// Check.
	kept, err := keptMedia(ctx, save.Field, items, existing)
	if err != nil {
		return nil, err
	}
	// Before the deletions, since a chosen file may be one that this save
	// takes out of the collection.
	sources, err := c.sources(ctx, items)
	if err != nil {
		return nil, err
	}
	texts, err := c.texts(ctx)
	if err != nil {
		return nil, err
	}
	before, places := make([]string, len(existing)), make(map[string]int, len(existing))
	changed := false
	// Deleted first, so that Spatie's own limit of the collection never
	// takes a media that the value keeps.
	for at, m := range existing {
		before[at], places[canonical(m.UUID)] = m.Name, at
		if _, ok := kept[canonical(m.UUID)]; ok {
			continue
		}
		if err := library.Delete(ctx, m.ID); err != nil {
			return nil, err
		}
		changed = true
	}
	after := make([]string, len(items))
	for place, item := range items {
		after[place] = strings.TrimSpace(item.Name)
		order := int64(place) + 1
		if !item.IsNew() {
			id := canonical(item.UUID)
			old := kept[id]
			m := old
			if !texts.isEmpty() {
				m.CustomProperties = texts.apply(old.CustomProperties, old.MIMEType, item.sent())
			}
			if arrange(&m, item, order) || !maps.EqualFunc(m.CustomProperties, old.CustomProperties, reflect.DeepEqual) {
				if err := library.Save(ctx, &m); err != nil {
					return nil, err
				}
				changed = true
			}
			before[places[id]], after[place] = logged(ctx, texts, old, m), logged(ctx, texts, m, old)
			continue
		}
		changed = true
		at := fmt.Sprintf("%s.%d", save.Field, place)
		if item.Existing != "" {
			source, found := sources[canonical(item.Existing)]
			if err := c.copy(ctx, library, owner, source, found, item, order, save, at); err != nil {
				return nil, err
			}
			continue
		}
		upload, err := save.Upload(ctx, item.Upload)
		if err != nil {
			return nil, err
		}
		if err := c.add(ctx, library, owner, upload, item, order, save, at); err != nil {
			return nil, err
		}
	}
	if !changed {
		return nil, nil
	}

	return &form.Change{Old: before, New: after}, nil
}

// Replicate copies the media of source's collection to replica, with their
// names, order and crops, and their conversions made again.
func (c *MediaCollection[M]) Replicate(ctx context.Context, source, replica *M, save *form.Save) error {
	library := spatie.From(ctx)
	from, err := spatie.OwnerOf(source)
	if err != nil {
		return err
	}
	to, err := spatie.OwnerOf(replica)
	if err != nil {
		return err
	}
	media, err := library.GetMedia(ctx, from, c.name())
	if err != nil {
		return err
	}
	for _, m := range media {
		copied, err := library.Copy(ctx, m.ID, to, c.name(), c.collection.Disk)
		if copied.OriginalPath != "" {
			save.OnRollback(removeFiles(copied))
		}
		if err != nil {
			return err
		}
	}

	return nil
}

// owned returns record's media in the collection by their UUIDs, none on a
// create, read only when items keep a media.
func (c *MediaCollection[M]) owned(ctx context.Context, record *M, items []MediaItem) (map[string]spatie.Media, error) {
	owned := map[string]spatie.Media{}
	if record == nil || !slices.ContainsFunc(items, func(item MediaItem) bool { return !item.IsNew() }) {
		return owned, nil
	}
	owner, err := spatie.OwnerOf(record)
	if err != nil {
		return nil, err
	}
	media, err := spatie.From(ctx).GetMedia(ctx, owner, c.name())
	if err != nil {
		return nil, err
	}
	for _, m := range media {
		owned[canonical(m.UUID)] = m
	}

	return owned, nil
}

// add hands upload's stream to Spatie with its name, its place, its crop and
// its texts.
func (c *MediaCollection[M]) add(ctx context.Context, library *spatie.Library, owner spatie.Owner, upload *form.Upload, item MediaItem, order int64, save *form.Save, at string) (err error) {
	file, err := upload.Open(ctx)
	if err != nil {
		return err
	}
	defer func() { err = errors.Join(err, file.Close()) }()
	adder := library.AddMediaFromStream(owner, upload.Name(), file).UsingName(strings.TrimSpace(item.Name)).SetOrder(order)
	if item.Crop != nil {
		adder.WithManipulations(cropped(nil, item.Crop))
	}
	texts, err := c.texts(ctx)
	if err != nil {
		return err
	}
	if !texts.isEmpty() {
		adder.WithCustomProperties(texts.apply(nil, file.ContentType, item.sent()))
	}

	return c.store(ctx, adder, save, at)
}

// store puts adder's file on the collection's disk, and names one that the
// collection refuses at at. Spatie writes the file before the row commits,
// so a rolled-back save removes it.
func (c *MediaCollection[M]) store(ctx context.Context, adder *spatie.FileAdder, save *form.Save, at string) error {
	if c.collection.ConversionsDisk != "" {
		adder.StoringConversionsOnDisk(c.collection.ConversionsDisk)
	}
	added, err := adder.ToMediaCollection(ctx, c.name(), c.collection.Disk)
	if added.OriginalPath != "" {
		save.OnRollback(removeFiles(added))
	}

	return refused(ctx, at, err)
}

// itemProblem returns the problem of an item that no record has: a blank or
// long name, or an empty crop.
func itemProblem(ctx context.Context, item MediaItem) string {
	name := strings.TrimSpace(item.Name)
	switch {
	case name == "":
		return lang.Get(ctx, "Give the media a name.")
	case utf8.RuneCountInString(name) > longestName:
		return lang.Get(ctx, "The media's name is longer than :count characters.", "count", longestName)
	case item.Crop != nil && (item.Crop.Width == 0 || item.Crop.Height == 0):
		return lang.Get(ctx, "The crop has no width or no height.")
	}

	return ""
}

// textProblem returns the problem with the texts that item, over the stored m,
// would have.
func textProblem(ctx context.Context, texts mediaTexts, m spatie.Media, item MediaItem) string {
	return texts.problem(ctx, m.CustomProperties, m.MIMEType, item.sent(), strings.TrimSpace(item.Name))
}

// mimeTypeOf returns the MIME type of an upload, whose file has the extension
// of its contents.
func mimeTypeOf(ctx context.Context, upload *form.Upload) (string, error) {
	file, err := upload.Open(ctx)
	if err != nil {
		return "", err
	}

	return file.ContentType, file.Close()
}

// logged returns m in the activity log, with its texts and its crop that
// other doesn't have.
func logged(ctx context.Context, texts mediaTexts, m, other spatie.Media) string {
	changes := texts.changed(ctx, m.CustomProperties, other.CustomProperties, m.MIMEType)
	if crop := cropOf(m); crop != nil && !sameCrop(crop, cropOf(other)) {
		changes = append(changes, fmt.Sprintf("%s: %d × %d, %d, %d", lang.Get(ctx, "Cropped"), crop.Width, crop.Height, crop.X, crop.Y))
	}
	if len(changes) == 0 {
		return m.Name
	}

	return m.Name + " (" + strings.Join(changes, "; ") + ")"
}

// canonical returns id in one form, so that two spellings of a UUID match.
func canonical(id string) string {
	if parsed, err := uuid.Parse(id); err == nil {
		return parsed.String()
	}

	return id
}

// keptMedia returns the record's media that items keep, by UUID, or the
// field's errors at the places of those that aren't the record's.
func keptMedia(ctx context.Context, field string, items []MediaItem, existing []spatie.Media) (map[string]spatie.Media, error) {
	stored := make(map[string]spatie.Media, len(existing))
	for _, m := range existing {
		stored[canonical(m.UUID)] = m
	}
	kept := map[string]spatie.Media{}
	var invalid validation.Errors
	for place, item := range items {
		if item.IsNew() {
			continue
		}
		id := canonical(item.UUID)
		m, ok := stored[id]
		if _, twice := kept[id]; !ok || twice {
			invalid.Add(fmt.Sprintf("%s.%d", field, place), lang.Get(ctx, "The media isn't one of this record's collection."))
			continue
		}
		kept[id] = m
	}

	return kept, inputError(invalid)
}

// arrange gives m the place, the name and the crop that item holds, and
// reports whether any changed.
func arrange(m *spatie.Media, item MediaItem, order int64) bool {
	changed := false
	if m.Order != order {
		m.Order = order
		changed = true
	}
	if name := strings.TrimSpace(item.Name); m.Name != name {
		m.Name = name
		changed = true
	}
	if !sameCrop(cropOf(*m), item.Crop) {
		m.Manipulations = cropped(m.Manipulations, item.Crop)
		changed = true
	}

	return changed
}

// cropped returns manipulations with crop in place of their own, or with
// none.
func cropped(manipulations map[string][]spatie.Manipulation, crop *Crop) map[string][]spatie.Manipulation {
	var every []spatie.Manipulation
	for _, manipulation := range manipulations[everyConversion] {
		if manipulation.Operation != manualCrop {
			every = append(every, manipulation)
		}
	}
	if crop != nil {
		every = append(every, crop.manipulation())
	}
	changed := map[string][]spatie.Manipulation{}
	maps.Copy(changed, manipulations)
	if len(every) == 0 {
		delete(changed, everyConversion)
	} else {
		changed[everyConversion] = every
	}

	return changed
}

// refused returns the field's error at at for a file that Spatie refuses, or
// err itself for any other failure.
func refused(ctx context.Context, at string, err error) error {
	var message string
	switch {
	case err == nil:
		return nil
	case errors.Is(err, spatie.ErrRejected):
		message = lang.Get(ctx, "The collection doesn't take this type of file.")
	case errors.Is(err, spatie.ErrTooLarge):
		message = lang.Get(ctx, "The file is larger than the media library takes.")
	case errors.Is(err, spatie.ErrFileName):
		message = lang.Get(ctx, "The file's name isn't one that the collection takes.")
	default:
		return err
	}

	return refusedAt(at, message)
}

func refusedAt(at, message string) error {
	var invalid validation.Errors
	invalid.Add(at, message)

	return inputError(invalid)
}

func inputError(invalid validation.Errors) error {
	if len(invalid) == 0 {
		return nil
	}

	return &web.InputError{Fields: invalid}
}

// removeFiles removes what a rolled-back save leaves of m on its disks: the
// files that Spatie wrote before the row that names them.
func removeFiles(m spatie.Media) func(ctx context.Context) {
	return func(ctx context.Context) {
		paths := map[string][]string{m.Disk: {m.OriginalPath}}
		for _, path := range m.GeneratedConversions {
			paths[m.ConversionsDisk] = append(paths[m.ConversionsDisk], path)
		}
		for _, images := range m.ResponsiveImages {
			for _, image := range images {
				paths[m.ConversionsDisk] = append(paths[m.ConversionsDisk], image.Path)
			}
		}
		for disk, paths := range paths {
			err := storage.Use(disk).DeleteMany(ctx, paths)
			if failed, ok := errors.AsType[*storage.DeleteError](err); ok {
				for _, failure := range failed.Failures {
					laravel.Report(ctx, fmt.Errorf("medialibrary: a rolled-back media's file %s stays on the %s disk: %w", failure.Path, disk, failure.Err))
				}
			} else if err != nil {
				laravel.Report(ctx, fmt.Errorf("medialibrary: a rolled-back media's files stay on the %s disk: %w", disk, err))
			}
		}
	}
}
