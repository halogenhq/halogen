package medialibrary

import (
	"context"
	"errors"
	"io"
	"net/http"
	"slices"
	"strconv"
	"strings"
	"time"

	spatie "github.com/spatie/laravel-medialibrary-go"
	"go.laravel.com/db"
	"go.laravel.com/lang"
	"go.laravel.com/model"
	"go.laravel.com/rate"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

// MediaKind is what a media's MIME type says that it is.
type MediaKind string

// The values of MediaKind.
const (
	MediaKindImage    MediaKind = "image"
	MediaKindVideo    MediaKind = "video"
	MediaKindAudio    MediaKind = "audio"
	MediaKindDocument MediaKind = "document"
	MediaKindOther    MediaKind = "other"
)

var mediaKinds = []MediaKind{MediaKindImage, MediaKindVideo, MediaKindAudio, MediaKindDocument, MediaKindOther}

// The prefixes of the documents' MIME types, office files included.
var documents = []string{"application/pdf", "text/", "application/msword", "application/vnd.", "application/rtf"}

// Label returns the kind's name, as the Media page shows it in the
// request's locale.
func (k MediaKind) Label() string {
	switch k {
	case MediaKindImage:
		return "Image"
	case MediaKindVideo:
		return "Video"
	case MediaKindAudio:
		return "Audio"
	case MediaKindDocument:
		return "Document"
	}

	return "Other"
}

func (k MediaKind) color() schema.Color {
	switch k {
	case MediaKindImage:
		return schema.ColorSuccess
	case MediaKindVideo:
		return schema.ColorInfo
	case MediaKindAudio:
		return schema.ColorWarning
	case MediaKindDocument:
		return schema.ColorPrimary
	}

	return schema.ColorGray
}

func kindOf(mimeType string) MediaKind {
	switch {
	case strings.HasPrefix(mimeType, "image/"):
		return MediaKindImage
	case strings.HasPrefix(mimeType, "video/"):
		return MediaKindVideo
	case strings.HasPrefix(mimeType, "audio/"):
		return MediaKindAudio
	case slices.ContainsFunc(documents, func(prefix string) bool { return strings.HasPrefix(mimeType, prefix) }):
		return MediaKindDocument
	}

	return MediaKindOther
}

// narrow keeps the media of the kind.
func (k MediaKind) narrow(media *model.Builder[spatie.Media]) *model.Builder[spatie.Media] {
	prefixes := []string{string(k) + "/"}
	if k == MediaKindDocument || k == MediaKindOther {
		prefixes = documents
	}
	if k == MediaKindOther {
		for _, prefix := range slices.Concat([]string{"image/", "video/", "audio/"}, documents) {
			media = media.WhereNotLike("mime_type", prefix+"%", true)
		}

		return media
	}

	return media.WhereGroup(func(q *model.Builder[spatie.Media]) *model.Builder[spatie.Media] {
		for _, prefix := range prefixes {
			q = q.OrWhereLike("mime_type", prefix+"%", true)
		}

		return q
	})
}

// MediaFile is a media of any collection of any record, as the Media page
// lists it.
type MediaFile struct {
	ID       int64  `json:"id"`
	Name     string `json:"name"`
	FileName string `json:"file_name"`
	// OwnerType is the morph name of the record that owns it, such as
	// meetup.
	OwnerType string `json:"owner_type"`
	OwnerID   string `json:"owner_id"`
	// Owner is the owner's title for a user who may view it, or else its
	// morph name.
	Owner string `json:"owner"`
	// OwnerDetail is what kind of record the owner is, or its key for a user
	// who may not view it.
	OwnerDetail string `json:"owner_detail"`
	// OwnerURL is the owner's page, for a user who may open it.
	OwnerURL   string    `json:"owner_url"`
	Collection string    `json:"collection"`
	MIMEType   string    `json:"mime_type"`
	Kind       MediaKind `json:"kind"`
	// Size is in bytes.
	Size int64 `json:"size"`
	// Conversions are the names of the conversions that it has.
	Conversions []string `json:"conversions"`
	// Preview is its preview, as the plugin's Preview names it.
	Preview *string `json:"preview"`
	// HasAlternativeText is whether an image has an alternative text or is
	// decorative, where the plugin declares one.
	HasAlternativeText *bool `json:"has_alternative_text"`
	// Texts are its texts, as the plugin's Properties declare them.
	Texts     MediaTextsValue `json:"texts"`
	CreatedAt time.Time       `json:"created_at"`
}

func fileOf(ctx context.Context, m spatie.Media, links *links, preview string, texts mediaTexts) (MediaFile, error) {
	shown, err := links.preview(ctx, m, preview)
	if err != nil {
		return MediaFile{}, err
	}
	conversions := []string{}
	for name := range m.GeneratedConversions {
		if m.HasGeneratedConversion(name) {
			conversions = append(conversions, name)
		}
	}
	slices.Sort(conversions)

	return MediaFile{
		ID: m.ID, Name: m.Name, FileName: m.FileName, OwnerType: m.OwnerType, OwnerID: m.OwnerID,
		Owner: m.OwnerType, OwnerDetail: m.OwnerID,
		Collection: m.CollectionName, MIMEType: m.MIMEType, Kind: kindOf(m.MIMEType), Size: m.Size,
		Conversions: conversions, Preview: shown, CreatedAt: m.CreatedAt,
		HasAlternativeText: texts.describes(m.CustomProperties, m.MIMEType), Texts: textsValue(m, texts),
	}, nil
}

// MediaFiles are the media of every collection, which Spatie's default store
// keeps in its media table. An application that keeps its media in a model
// of its own, or in the PHP package's table, has none of them listed.
type MediaFiles[U MediaUser] struct{}

// Capabilities returns the columns that the list sorts by, that it searches
// and the kind that it filters by.
func (MediaFiles[U]) Capabilities() halogen.SourceCapabilities {
	return halogen.SourceCapabilities{
		Sortable:   []string{"id", "name"},
		Searchable: true,
		Filterable: []string{"owner_type", "collection", "kind", "has_alternative_text"},
	}
}

// Records returns the page of media that query asks for.
func (MediaFiles[U]) Records(ctx context.Context, query halogen.SourceQuery, _ *U) (halogen.SourcePage[MediaFile], error) {
	var page halogen.SourcePage[MediaFile]
	plugin, err := settingsOf(ctx)
	if err != nil {
		return page, err
	}
	texts := plugin.pageTexts()
	media := model.Query[spatie.Media]()
	if search := query.Search; search != "" {
		media = media.WhereGroup(func(q *model.Builder[spatie.Media]) *model.Builder[spatie.Media] {
			q = q.WhereContains("name", search)
			for _, column := range append(texts.paths(), "file_name") {
				q = q.OrWhereGroup(func(q *model.Builder[spatie.Media]) *model.Builder[spatie.Media] {
					return q.WhereContains(column, search)
				})
			}

			return q
		})
	}
	if owner := query.Filters["owner_type"].Value; owner != "" {
		media = media.Where("owner_type", "=", owner)
	}
	if collection := query.Filters["collection"].Value; collection != "" {
		media = media.Where("collection_name", "=", collection)
	}
	if kind := MediaKind(query.Filters["kind"].Value); slices.Contains(mediaKinds, kind) {
		media = kind.narrow(media)
	}
	switch query.Filters["has_alternative_text"].Value {
	case "1", "true":
		media = texts.narrow(media, true)
	case "0", "false":
		media = texts.narrow(media, false)
	}
	total, err := media.Count(ctx)
	if err != nil {
		return page, err
	}
	byKey := false
	for _, level := range query.Sort {
		column := "id"
		if level.Name == "name" {
			column = "name"
		}
		byKey = byKey || column == "id"
		if level.Descending {
			media = media.OrderByDesc(column)
		} else {
			media = media.OrderBy(column)
		}
	}
	if !byKey {
		media = media.OrderBy("id")
	}
	found, err := media.Offset(query.Offset()).Limit(query.PerPage).Get(ctx)
	if err != nil {
		return page, err
	}
	page.Rows, err = filesOf(ctx, found)
	page.Total = &total

	return page, err
}

func filesOf(ctx context.Context, media []spatie.Media) ([]MediaFile, error) {
	plugin, err := settingsOf(ctx)
	if err != nil {
		return nil, err
	}
	links := newLinks(ctx, "")
	files := make([]MediaFile, len(media))
	owners := map[string][]string{}
	for at, m := range media {
		if files[at], err = fileOf(ctx, m, links, plugin.pagePreview(), plugin.pageTexts()); err != nil {
			return nil, err
		}
		if !slices.Contains(owners[m.OwnerType], m.OwnerID) {
			owners[m.OwnerType] = append(owners[m.OwnerType], m.OwnerID)
		}
	}
	for kind, keys := range owners {
		named, err := halogen.RecordLinks(ctx, kind, keys)
		if err != nil {
			return nil, err
		}
		for at := range files {
			file := &files[at]
			if owner, ok := named[file.OwnerID]; ok && file.OwnerType == kind {
				file.Owner, file.OwnerDetail, file.OwnerURL = owner.Title, owner.ModelLabel, owner.URL
			}
		}
	}

	return files, nil
}

// Find returns the media whose ID is key, or nil.
func (MediaFiles[U]) Find(ctx context.Context, key string, _ *U) (*MediaFile, error) {
	m, found, err := findMedia(ctx, key)
	if err != nil || !found {
		return nil, err
	}
	files, err := filesOf(ctx, []spatie.Media{m})
	if err != nil {
		return nil, err
	}

	return &files[0], nil
}

// Exists reports whether a media's ID is key. Whoever may list the media
// finds every one, so one that Find doesn't give is deleted.
func (MediaFiles[U]) Exists(ctx context.Context, key string) (bool, error) {
	_, found, err := findMedia(ctx, key)

	return found, err
}

// Delete deletes the media whose ID is key, and its files once the deletion
// commits.
func (MediaFiles[U]) Delete(ctx context.Context, key string, _ *U) error {
	m, found, err := findMedia(ctx, key)
	if err != nil {
		return err
	}
	if !found {
		return web.Errorf(http.StatusNotFound, "Not Found")
	}

	return spatie.From(ctx).Delete(ctx, m.ID)
}

func findMedia(ctx context.Context, key string) (spatie.Media, bool, error) {
	id, err := strconv.ParseInt(key, 10, 64)
	if err != nil {
		return spatie.Media{}, false, nil
	}
	m, err := spatie.From(ctx).Find(ctx, id)
	if db.IsNotFound(err) {
		return spatie.Media{}, false, nil
	}

	return m, err == nil, err
}

// DownloadMedia streams a media's original from its disk.
type DownloadMedia[U MediaUser] struct{}

// Definition labels the action.
func (DownloadMedia[U]) Definition(d *action.Definition[MediaFile, struct{}]) *action.Definition[MediaFile, struct{}] {
	return d.Label("Download").Icon(schema.IconDownload).Downloads()
}

// Authorize lets the users who see the media library download an original.
func (DownloadMedia[U]) Authorize(ctx context.Context, user *U, _ *MediaFile) error {
	return View[U]()(ctx, user)
}

// Handle streams the original.
func (DownloadMedia[U]) Handle(ctx context.Context, file *MediaFile, _ *U, _ struct{}) (*action.Result, error) {
	library := spatie.From(ctx)
	m, err := library.Find(ctx, file.ID)
	if err != nil {
		return nil, err
	}
	original, err := library.ReadStream(ctx, m, "")
	if err != nil {
		return nil, err
	}

	return action.Download(m.FileName, func(w io.Writer) (err error) {
		defer func() { err = errors.Join(err, original.Close()) }()
		_, err = io.Copy(w, original)

		return err
	}), nil
}

// EditMediaInput is the name and the texts that [EditMedia] gives a media.
type EditMediaInput struct {
	Name  string           `json:"name"`
	Texts *MediaTextsValue `json:"texts,omitzero"`
}

// EditMedia edits a media's name and the texts that the plugin declares. Its
// file keeps its name.
type EditMedia[U MediaUser] struct{ hasTexts bool }

// Definition labels the action and asks for the name and the texts.
func (a EditMedia[U]) Definition(d *action.Definition[MediaFile, EditMediaInput]) *action.Definition[MediaFile, EditMediaInput] {
	return d.Label("Edit").
		Icon(schema.IconPencil).
		ModalSubmitActionLabel("Save changes").
		Schema(func(in *EditMediaInput) []form.Component {
			fields := []form.Component{form.NewTextInput(&in.Name).Label("Name").Required().MaxLength(longestName)}
			if a.hasTexts {
				fields = append(fields, form.NewCustomField(&in.Texts, mediaTextsComponent).
					Props(textsProps(mediaTexts{})).
					PropsFunc(func(ctx context.Context) (any, error) {
						plugin, err := settingsOf(ctx)
						if err != nil {
							return nil, err
						}

						return textsProps(plugin.pageTexts()), nil
					}).
					Label("Texts").
					HiddenLabel())
			}

			return fields
		}).
		FillFunc(func(_ context.Context, file *MediaFile) (EditMediaInput, error) {
			return EditMediaInput{Name: file.Name, Texts: &file.Texts}, nil
		})
}

// Authorize lets the users who change the media library edit a media.
func (EditMedia[U]) Authorize(ctx context.Context, user *U, _ *MediaFile) error {
	return Manage[U]()(ctx, user)
}

// Handle saves the media's name and texts.
func (EditMedia[U]) Handle(ctx context.Context, file *MediaFile, _ *U, input EditMediaInput) (*action.Result, error) {
	plugin, err := settingsOf(ctx)
	if err != nil {
		return nil, err
	}
	library := spatie.From(ctx)
	m, err := library.Find(ctx, file.ID)
	if err != nil {
		return nil, err
	}
	m.Name = strings.TrimSpace(input.Name)
	if texts := plugin.pageTexts(); !texts.isEmpty() {
		var sent sentTexts
		if input.Texts != nil {
			sent = sentTexts{input.Texts.Properties, input.Texts.Decorative}
		}
		if problem := texts.problem(ctx, m.CustomProperties, m.MIMEType, sent, m.Name); problem != "" {
			return nil, refusedAt("texts", problem)
		}
		m.CustomProperties = texts.apply(m.CustomProperties, m.MIMEType, sent)
	}
	if err := library.Save(ctx, &m); err != nil {
		return nil, err
	}
	file.Name = m.Name

	return action.Success(lang.Get(ctx, "The media is saved.")), nil
}

// RegenerateConversions queues a media's conversions on Spatie's queue,
// which its worker generates again from the definitions of its library.
type RegenerateConversions[U MediaUser] struct{}

// Definition labels the action, asks for a confirmation and lets a user run
// it three times an hour on a media.
func (RegenerateConversions[U]) Definition(d *action.Definition[MediaFile, struct{}]) *action.Definition[MediaFile, struct{}] {
	return d.Label("Regenerate conversions").
		Icon(schema.IconRefreshCw).
		RequiresConfirmation().
		ModalDescription("A worker of the media queue generates the media's conversions again.").
		// The same definitions give the same conversions, so three runs an hour leave room to retry a failed one.
		RateLimit(rate.PerHour(3))
}

// Authorize lets the users who change the media library regenerate a
// media's conversions.
func (RegenerateConversions[U]) Authorize(ctx context.Context, user *U, _ *MediaFile) error {
	return Manage[U]()(ctx, user)
}

// Handle queues each of the media's conversions with Spatie's Regenerate.
func (RegenerateConversions[U]) Handle(ctx context.Context, file *MediaFile, _ *U, _ struct{}) (*action.Result, error) {
	if err := spatie.From(ctx).Regenerate(ctx, file.ID, nil, false, true); err != nil {
		return nil, err
	}

	return action.Success(lang.Get(ctx, "The conversions are on their way.")), nil
}

// mediaResource is the Media page, at media-library since an application
// may have a resource of its own at media, filed where the plugin says. It
// deletes a media at a time, with no bulk action, since a media belongs to
// its record's form, whose collection may need it.
const mediaSlug = "media-library"

func mediaResource[U MediaUser](p *Plugin[U]) *halogen.StoreResource[MediaFile, U] {
	label := i18n.LabelOf("Media")
	if p.label != nil {
		label = *p.label
	}
	media := halogen.NewStoreResource(MediaFiles[U]{}, func(f *MediaFile) *int64 { return &f.ID }).
		Slug(mediaSlug).
		Policy(policy[U]()).
		ModelLabel("media").
		PluralModelLabel("media").
		NavigationLabel(label).
		NavigationIcon(schema.IconImages).
		RecordTitleAttribute(func(f *MediaFile) *string { return &f.Name }).
		WithoutCreatePage().
		WithoutEditPage().
		WithoutViewPage().
		Form(func(*MediaFile) *form.Form { return form.New() }).
		Table(func(f *MediaFile) *table.Table {
			media := mediaTable[U](f)
			if len(p.properties) > 0 {
				media.SearchPlaceholder("Search names and texts")
			}
			if (mediaTexts{properties: p.properties}).alternativeText() != nil {
				media.Filters(table.NewTernaryFilter(&f.HasAlternativeText).
					Label("Alternative text").TrueLabel("With alternative text").FalseLabel("Without alternative text"))
			}

			return media
		}).
		RecordActions(
			action.NewRecordAction(DownloadMedia[U]{}),
			action.NewRecordAction(EditMedia[U]{hasTexts: len(p.properties) > 0}),
			action.NewRecordAction(RegenerateConversions[U]{}),
			action.NewDeleteAction(),
		)
	switch {
	case p.cluster != nil:
		media.Cluster(p.cluster)
	case p.group != nil:
		media.NavigationGroup(*p.group)
	}

	return media
}

func mediaTable[U MediaUser](f *MediaFile) *table.Table {
	labels := make([]i18n.ValueLabel, len(mediaKinds))
	colors := make([]schema.ValueColor, len(mediaKinds))
	for at, kind := range mediaKinds {
		labels[at], colors[at] = table.ValueLabel(kind, kind.Label()), table.ValueColor(kind, kind.color())
	}

	return table.New(
		table.NewImageColumn(&f.Preview).Decorative().Square().ImageSize(40),
		table.NewTextColumn(&f.Name).Label("Name").Description(&f.FileName).Searchable().Sortable(),
		table.NewTextColumn(&f.Owner).Label("Owner").
			DescriptionFunc(func(_ context.Context, file *MediaFile) string { return file.OwnerDetail }).
			URLFunc(func(_ context.Context, file *MediaFile) (string, error) { return file.OwnerURL, nil }),
		table.NewTextColumn(&f.Collection).Label("Collection").Badge(),
		table.NewTextColumn(&f.Kind).Label("Type").Badge().Labels(labels...).Colors(colors...),
		table.NewTextColumn(&f.Size).Label("Size").DivideBy(1000).Numeric(1).Suffix(" kB"),
		table.NewTextColumn(&f.Conversions).Label("Conversions").Badge().Placeholder("None").ToggleableHiddenByDefault(),
		table.NewTextColumn(&f.CreatedAt).Label("Added").Since(),
	).
		Filters(
			table.NewSelectFilter(&f.OwnerType).Label("Owner").OptionsFunc[U](distinctOf[U]("owner_type")),
			table.NewSelectFilter(&f.Collection).Label("Collection").OptionsFunc[U](distinctOf[U]("collection_name")),
			table.NewSelectFilter(&f.Kind).Label("Type").EnumOptions(mediaKinds...),
		).
		DefaultSort(&f.ID, table.SortDirectionDesc).
		EmptyStateHeading("No media").
		EmptyStateDescription("The media that a record's form uploads show here.").
		EmptyStateIcon(schema.IconImages).
		Paginated(25, 50, 100)
}

// distinctOf returns the options of the values of column that Spatie's media
// table holds, each its own label, read with one query.
func distinctOf[U MediaUser](column string) func(ctx context.Context, _ *U) ([]schema.SelectOption, error) {
	return func(ctx context.Context, _ *U) ([]schema.SelectOption, error) {
		values, err := model.Query[spatie.Media]().Distinct().OrderBy(column).Pluck[string](ctx, column)
		if err != nil {
			return nil, err
		}
		options := make([]schema.SelectOption, len(values))
		for at, value := range values {
			options[at] = schema.SelectOption{Value: value, Label: value}
		}

		return options, nil
	}
}
