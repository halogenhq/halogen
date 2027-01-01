package documents

import (
	"context"
	"fmt"
	"reflect"
	"strconv"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/db"
	"go.laravel.com/lang"
	"go.laravel.com/mail"
	"go.laravel.com/model"
	"go.laravel.com/storage"
	"go.laravel.com/str"

	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/tenancy"
)

const mimeType = "application/pdf"

// attempts is how often a version that another user took meanwhile is counted
// again.
const attempts = 5

// KeptDocument is a file that the plugin keeps: one version of a record's
// document.
type KeptDocument struct {
	model.Model

	ID int64 `json:"id"`
	// Document is the ID of its Document.
	Document string `json:"document"`
	// RecordType is the morph name of its record, such as order.
	RecordType string `json:"record_type"`
	RecordKey  string `json:"record_key"`
	// Tenant is the key of the tenant that it was made under, or "".
	Tenant string `json:"tenant"`
	// DocumentKey is the key that the user chose, or "".
	DocumentKey string `json:"document_key"`
	// Version counts from 1, which the first opening makes.
	Version int64  `json:"version"`
	Disk    string `json:"disk"`
	Path    string `json:"path"`
	// Name is what it opens and downloads as.
	Name string `json:"name"`
	// Size is in bytes.
	Size int64 `json:"size"`
	// MadeBy is the name of the user who made it, nil for the application's
	// own code.
	MadeBy    *string   `json:"made_by"`
	CreatedAt time.Time `json:"created_at"`
	UpdatedAt time.Time `json:"updated_at"`
}

// TableName names the plugin's table.
func (KeptDocument) TableName() string { return "halogen_documents" }

// Contents reads the file from its disk.
func (k *KeptDocument) Contents(ctx context.Context) ([]byte, error) {
	return storage.From(ctx).Disk(k.Disk).Get(ctx, k.Path)
}

// Attachment returns the file as an email's attachment, which the email reads
// as it is sent.
func (k *KeptDocument) Attachment() mail.Attachment {
	return mail.AttachDisk(k.Disk, k.Path).As(k.Name).WithMime(mimeType)
}

// Forget deletes the file and its row, which stays when the disk can't delete
// the file.
func (k *KeptDocument) Forget(ctx context.Context) error {
	if err := storage.From(ctx).Disk(k.Disk).Delete(ctx, k.Path); err != nil {
		return err
	}
	_, err := model.Query[KeptDocument]().WhereEq("id", k.ID).Delete(ctx)

	return err
}

// DocumentSend is an email that carried a kept document.
type DocumentSend struct {
	model.Model

	ID         int64  `json:"id"`
	DocumentID int64  `json:"document_id"`
	Recipient  string `json:"recipient"`
	// SentBy is the name of the user who sent it.
	SentBy    *string   `json:"sent_by"`
	CreatedAt time.Time `json:"created_at"`
	UpdatedAt time.Time `json:"updated_at"`
}

// TableName names the plugin's table.
func (DocumentSend) TableName() string { return "halogen_document_sends" }

// Kept returns the newest file that the plugin keeps of record's document under
// key, "" for a document without keys, or nil without one.
func Kept[M, U any](ctx context.Context, document Document[M, U], record *M, key string) (*KeptDocument, error) {
	return newest(ctx, document.ID(), record, key)
}

// Keep returns the file that the plugin keeps of record's document under key,
// which it makes when there is none, such as from the listener that an
// invoice's issue runs:
//
//	_, err := documents.Keep(ctx, Invoice{}, &order, "")
func Keep[M, U any](ctx context.Context, document Document[M, U], record *M, key string) (*KeptDocument, error) {
	s, err := sourceOf(document)
	if err != nil {
		return nil, err
	}

	return s.keep(ctx, record, key, nil)
}

// Remake makes another version of record's document under key, and leaves the
// older ones.
func Remake[M, U any](ctx context.Context, document Document[M, U], record *M, key string) (*KeptDocument, error) {
	s, err := sourceOf(document)
	if err != nil {
		return nil, err
	}

	return s.remake(ctx, record, key, nil)
}

// KeptFiles returns the files that the plugin keeps of the records of M whose
// keys are keys, newest first, for an entry on their View page:
//
//	entries.NewLoadedFileEntry("documents", func(o *models.Order) int64 { return o.ID }, documents.KeptFiles[models.Order]).
//		Disk("local")
//
// The entry's disk is the one that DOCUMENTS_DISK names. Whoever sees the
// entry opens the files, so it is VisibleFor who may.
func KeptFiles[M any, K comparable](ctx context.Context, keys []K) (map[K][]entries.EntryFile, error) {
	byText := make(map[string]K, len(keys))
	texts := make([]string, len(keys))
	for i, key := range keys {
		texts[i] = fmt.Sprint(key)
		byText[texts[i]] = key
	}
	kept, err := inTenant(ctx).
		WhereEq("record_type", model.MorphName[M]()).
		WhereIn("record_key", texts).
		WhereEq("disk", diskName(ctx)).
		OrderByDesc("id").
		Get(ctx)
	if err != nil {
		return nil, err
	}
	files := make(map[K][]entries.EntryFile, len(keys))
	for _, file := range kept {
		key := byText[file.RecordKey]
		files[key] = append(files[key], entries.EntryFile{Path: file.Path, Name: file.Name})
	}

	return files, nil
}

// source makes, keeps and emails the files of one document.
type source[M, U any] struct {
	document   Document[M, U]
	definition *Definition[M]
}

func sourceOf[M, U any](document Document[M, U]) (*source[M, U], error) {
	definition, err := define(document)
	if err != nil {
		return nil, err
	}

	return &source[M, U]{document: document, definition: definition}, nil
}

func (s *source[M, U]) keep(ctx context.Context, record *M, key string, madeBy *string) (*KeptDocument, error) {
	id := s.definition.id
	if kept, err := newest(ctx, id, record, key); err != nil || kept != nil {
		return kept, err
	}
	file, err := s.print(ctx, record, key)
	if err != nil {
		return nil, err
	}
	kept, err := s.create(ctx, file, record, key, 1, madeBy)
	if err == nil {
		return kept, nil
	}
	file.discard(ctx)
	if !db.IsUniqueViolation(err) {
		return nil, err
	}
	// Another opening made the first version meanwhile, which both then open.
	if first, other := newest(ctx, id, record, key); other != nil || first != nil {
		return first, other
	}

	return nil, err
}

func (s *source[M, U]) remake(ctx context.Context, record *M, key string, madeBy *string) (*KeptDocument, error) {
	file, err := s.print(ctx, record, key)
	if err != nil {
		return nil, err
	}
	for attempt := 1; ; attempt++ {
		kept, err := s.createNext(ctx, file, record, key, madeBy)
		if err == nil {
			return kept, nil
		}
		// Another user may have made this version meanwhile.
		if attempt == attempts || !db.IsUniqueViolation(err) {
			file.discard(ctx)

			return nil, err
		}
	}
}

func (s *source[M, U]) createNext(ctx context.Context, file *printedFile, record *M, key string, madeBy *string) (*KeptDocument, error) {
	version, err := versions(ctx, s.definition.id, record, key).Max[*int64](ctx, "version")
	if err != nil {
		return nil, err
	}
	if version == nil {
		version = new(int64(0))
	}

	return s.create(ctx, file, record, key, *version+1, madeBy)
}

func (s *source[M, U]) create(ctx context.Context, file *printedFile, record *M, key string, version int64, madeBy *string) (*KeptDocument, error) {
	kept := &KeptDocument{
		Document: s.definition.id, RecordType: model.MorphName[M](), RecordKey: keyOf(record), Tenant: tenantOf(ctx),
		DocumentKey: key, Version: version, Disk: file.disk, Path: file.path, Name: file.name, Size: file.size, MadeBy: madeBy,
	}
	if err := model.Create(ctx, kept); err != nil {
		return nil, err
	}

	return kept, nil
}

// printedFile is a file on its disk, which has no row yet.
type printedFile struct {
	disk, path, name string
	size             int64
}

func (s *source[M, U]) print(ctx context.Context, record *M, key string) (*printedFile, error) {
	made, err := s.printed(ctx, record, key)
	if err != nil {
		return nil, err
	}
	// No one guesses the path, and a version never writes over another's file.
	path := fmt.Sprintf("documents/%s/%s.pdf", s.definition.id, str.ULID())
	disk := diskName(ctx)
	if err := storage.From(ctx).Disk(disk).Put(ctx, path, made.bytes); err != nil {
		return nil, err
	}

	return &printedFile{disk: disk, path: path, name: made.name, size: int64(len(made.bytes))}, nil
}

func (f *printedFile) discard(ctx context.Context) {
	if err := storage.From(ctx).Disk(f.disk).Delete(ctx, f.path); err != nil {
		laravel.Report(ctx, err)
	}
}

// send emails kept to recipient with the application's own words, and keeps
// when it went to whom.
func (s *source[M, U]) send(ctx context.Context, record *M, kept *KeptDocument, recipient string, sentBy *string) error {
	if s.definition.mail == nil {
		return errNoMail(s.definition)
	}
	locale := s.definition.localeOf(record)
	email := s.definition.mail(lang.WithLocale(ctx, locale), record, kept.Attachment())
	if err := mail.To(mail.Addr(recipient)).Locale(locale).Queue(ctx, email); err != nil {
		return err
	}

	return model.Create(ctx, &DocumentSend{DocumentID: kept.ID, Recipient: recipient, SentBy: sentBy})
}

func errNoMail[M any](d *Definition[M]) error { return d.problem("is emailed, and has no MailFunc") }

// prune deletes the files of document that are older than before, and returns
// how many.
func prune(ctx context.Context, document string, before time.Time) (int64, error) {
	var deleted int64
	for {
		old, err := model.Query[KeptDocument]().
			WhereEq("document", document).
			Where("created_at", "<", before).
			OrderBy("id").
			Limit(100).
			Get(ctx)
		if err != nil || len(old) == 0 {
			return deleted, err
		}
		for _, kept := range old {
			if err := kept.Forget(ctx); err != nil {
				return deleted, err
			}
			deleted++
		}
	}
}

// inTenant returns the kept documents of the request's tenant, or those made
// outside any.
func inTenant(ctx context.Context) *model.Builder[KeptDocument] {
	return model.Query[KeptDocument]().WhereEq("tenant", tenantOf(ctx))
}

func versions[M any](ctx context.Context, id string, record *M, key string) *model.Builder[KeptDocument] {
	return inTenant(ctx).
		WhereEq("document", id).
		WhereEq("record_type", model.MorphName[M]()).
		WhereEq("record_key", keyOf(record)).
		WhereEq("document_key", key)
}

func newest[M any](ctx context.Context, id string, record *M, key string) (*KeptDocument, error) {
	return orNil(versions(ctx, id, record, key).OrderByDesc("version").First(ctx))
}

// recordOf returns the record of M whose key reads key, or nil.
func recordOf[M any](ctx context.Context, key string) (*M, error) {
	field, err := model.KeyField(reflect.TypeFor[M]())
	if err != nil {
		return nil, err
	}
	switch kind := field.Type.Kind(); {
	case kind >= reflect.Int && kind <= reflect.Int64:
		id, err := strconv.ParseInt(key, 10, 64)
		if err != nil {
			return nil, nil
		}

		return orNil(model.Find[M](ctx, id))
	case kind >= reflect.Uint && kind <= reflect.Uint64:
		id, err := strconv.ParseUint(key, 10, 64)
		if err != nil {
			return nil, nil
		}

		return orNil(model.Find[M](ctx, id))
	}

	return orNil(model.Find[M](ctx, key))
}

func orNil[T any](found T, err error) (*T, error) {
	if db.IsNotFound(err) {
		return nil, nil
	}
	if err != nil {
		return nil, err
	}

	return &found, nil
}

func keyOf[M any](record *M) string { return fmt.Sprint(model.Keys([]M{*record})[0]) }

// settings is what the deploy sets.
type settings struct {
	disk string
}

func diskName(ctx context.Context) string { return laravel.ServicesOf[*settings](ctx).disk }

// A job reads the tenant's key as JSON, which an any would hold as a float.
func tenantOf(ctx context.Context) string {
	if key, ok := tenancy.Key[int64](ctx); ok {
		return strconv.FormatInt(key, 10)
	}
	if key, ok := tenancy.Key[string](ctx); ok {
		return key
	}
	if key, ok := tenancy.Key[any](ctx); ok {
		return fmt.Sprint(key)
	}

	return ""
}
