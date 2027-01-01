package signature

import (
	"context"
	"fmt"
	"strings"
	"time"
	"unicode/utf8"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/lang"
	"go.laravel.com/model"
	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

const (
	longestSigner = 255
	maxKilobytes  = 512
)

// Value is a signature as a form holds it: the one that the record holds,
// with its ID, or one that the form gives, with its upload.
type Value struct {
	// ID is the saved signature's own key.
	ID int64 `json:"id,omitzero"`
	// Signer is the name of the person who signed.
	Signer string `json:"signer"`
	// Method is how they signed.
	Method SigningMethod `json:"method,omitzero"`
	// Upload is the token of a new signature's picture.
	Upload string `json:"upload,omitzero"`
	// Statement is what the signer of a saved one agreed to.
	Statement *string `json:"statement,omitzero"`
	// SignedAt is when the save stored it.
	SignedAt *time.Time `json:"signedAt,omitzero"`
	// URL is the link of the picture, in the panel's own pages alone, which
	// ends after thirty minutes.
	URL *string `json:"url,omitzero"`
	// Clearable is whether the user may clear it, in the panel's own pages
	// alone.
	Clearable *bool `json:"clearable,omitzero"`
}

// Signature is one signature of the records of M, which a field, an action's
// input, an entry, a column and a filter share. Nobody changes a saved one,
// and nobody clears it but those whom ClearableFor names.
type Signature[M any] struct {
	name         string
	label        *i18n.Label
	statement    *i18n.Label
	clearableFor *form.RelatedAbility[M]
}

// New returns the signature named name of the records of M, which tells it
// from a record's others, and names its column and its filter.
func New[M any](name string) *Signature[M] {
	return &Signature[M]{name: name}
}

// Label sets what the field, the entry, the column and the filter are
// called, such as "Received by".
func (s *Signature[M]) Label[T i18n.Words](label T) *Signature[M] {
	s.label = new(i18n.LabelOf(label))

	return s
}

// Statement sets what the signer agrees to. Each signature keeps the words
// that its signer read.
func (s *Signature[M]) Statement[T i18n.Words](statement T) *Signature[M] {
	s.statement = new(i18n.LabelOf(statement))

	return s
}

// ClearableFor lets the users whom ability allows over the record clear a
// saved signature in the field, and sign again. Nobody may by default. The
// panel lists one that ability.NewRecord declares, and its AuthorizeFunc hooks
// answer it, such as from a user's roles.
func (s *Signature[M]) ClearableFor[U any, A ~func(*M) auth.Ability[U]](ability A) *Signature[M] {
	s.clearableFor = form.NewRelatedAbility(ability)

	return s
}

// Field returns the field that signs the record, over field, a pointer to a
// field of the probe that no column holds, tagged db:"-".
func (s *Signature[M]) Field(field **Value) *form.CustomField {
	return s.pad(form.NewRelatedCustomField[M](field, padComponent, s))
}

// Input returns the input of an action's modal, whose Handle gives the
// value to [Signature.Sign]. Name it as the signature.
func (s *Signature[M]) Input(field **Value) *form.CustomField {
	return s.pad(form.NewCustomField(field, padComponent)).Rules(accepted{})
}

// Entry returns who signed, when and on what, with the picture, over the
// field of the probe that the form's field takes too. It reads that field's
// value, so the form has the field as well.
func (s *Signature[M]) Entry(field **Value) *entries.CustomEntry {
	entry := entries.NewRelatedCustomEntry(field, entryComponent).PropsFunc(func(ctx context.Context) (any, error) {
		return entryProps{reader: readerOf(ctx), Labels: shownLabels()}, nil
	})
	if s.label != nil {
		entry.Label(*s.label)
	}

	return entry
}

// Column returns the picture, which the signer's name describes. Give it
// the field's VisibleFor.
func (s *Signature[M]) Column() *table.ImageColumn {
	column := table.NewRelatedImageColumn(s.name, images[M]{s})
	if s.label != nil {
		column.Label(*s.label)
	}

	return column
}

// Filter returns the filter that keeps the signed records, or those that
// nobody signed, in a panel whose users are Us. Whoever sees the table may
// use it, so leave it out of one that some users read without the field.
func (s *Signature[M]) Filter[U any]() *table.TernaryFilter {
	filter := table.NewQueryTernaryFilter(s.name).
		TrueLabel("Signed").
		FalseLabel("Not signed").
		QueryFunc(func(_ context.Context, query *model.Builder[M], _ *U, isSigned bool) (*model.Builder[M], error) {
			signed := db.Table(Signed{}.TableName()).Select("record_id").WhereEq("record_type", model.MorphName[M]()).WhereEq("name", s.name)
			if isSigned {
				return query.WhereIn(keyColumn[M](), signed), nil
			}
			return query.WhereNotIn(keyColumn[M](), signed), nil
		})
	if s.label != nil {
		filter.Label(*s.label)
	}

	return filter
}

// Sign signs record with value, the input of the running action's modal,
// for the user on ctx. The action's own Authorize says who may. Its error is
// the input's where the record is signed already.
func (s *Signature[M]) Sign(ctx context.Context, record *M, value *Value) (*Signed, error) {
	if value == nil {
		value = &Value{}
	}
	if problem := problemOf(ctx, value); problem != "" {
		return nil, refused(s.name, problem)
	}
	signed, err := s.IsSigned(ctx, record)
	if err != nil {
		return nil, err
	}
	if signed {
		return nil, refused(s.name, lang.Get(ctx, "The record is already signed."))
	}
	upload, err := form.TakeUpload(ctx, value.Upload)
	if err != nil {
		return nil, err
	}

	return s.store(ctx, record, value, upload, s.name, func(undo func(ctx context.Context)) { onRollback(ctx, undo) })
}

// onRollback runs undo where the transaction on ctx, if any, rolls back.
func onRollback(ctx context.Context, undo func(ctx context.Context)) {
	transaction, ok := db.ObserveTransaction(ctx)
	if !ok {
		return
	}
	laravel.OnFinish(ctx, func(ctx context.Context) error {
		if outcome, done := transaction.Outcome(); done && outcome == db.TransactionRolledBack {
			undo(ctx)
		}
		return nil
	})
}

// Find returns the signature of record, or nil where nobody signed.
func (s *Signature[M]) Find(ctx context.Context, record *M) (*Signed, error) {
	return firstOf(ctx, s.of(record))
}

// IsSigned reports whether somebody signed record.
func (s *Signature[M]) IsSigned(ctx context.Context, record *M) (bool, error) {
	return s.of(record).Exists(ctx)
}

// Clear deletes the signature of record and its picture, whoever asks.
func (s *Signature[M]) Clear(ctx context.Context, record *M) error {
	held, err := s.Find(ctx, record)
	if err != nil || held == nil {
		return err
	}

	return remove(ctx, held)
}

func (s *Signature[M]) of(record *M) *model.Builder[Signed] {
	return signaturesOf(record).WhereEq("name", s.name)
}

func firstOf(ctx context.Context, query *model.Builder[Signed]) (*Signed, error) {
	found, err := query.First(ctx)
	if db.IsNotFound(err) {
		return nil, nil
	}
	if err != nil {
		return nil, err
	}

	return &found, nil
}

// The engine finds these methods through the interfaces alone, so one whose
// signature drifts would stop running unnoticed.
var (
	_ form.RelatedAuthorizer[struct{}]      = (*Signature[struct{}])(nil)
	_ form.RelatedChecker[struct{}, *Value] = (*Signature[struct{}])(nil)
	_ form.RelatedVersioner[*Value]         = (*Signature[struct{}])(nil)
)

// held returns the signature of each of records, by the text of its key.
func (s *Signature[M]) held(ctx context.Context, records []*M) (map[string]Signed, error) {
	keys := make([]any, len(records))
	for at, record := range records {
		keys[at] = keyOf(record)
	}
	found, err := model.Query[Signed]().WhereEq("record_type", model.MorphName[M]()).WhereIn("record_id", keys).WhereEq("name", s.name).Get(ctx)
	if err != nil {
		return nil, err
	}
	held := make(map[string]Signed, len(found))
	for _, signed := range found {
		held[signed.RecordID] = signed
	}

	return held, nil
}

// Load returns the signature of each of records, with the link of its
// picture and whether the user may clear it in the panel's own pages.
func (s *Signature[M]) Load(ctx context.Context, records []*M) ([]*Value, error) {
	held, err := s.held(ctx, records)
	if err != nil {
		return nil, err
	}
	values := make([]*Value, len(records))
	for at, record := range records {
		signed, ok := held[fmt.Sprint(keyOf(record))]
		if !ok {
			continue
		}
		value := &Value{ID: signed.ID, Signer: signed.Signer, Method: signed.Method, Statement: signed.Statement, SignedAt: new(signed.SignedAt.UTC())}
		if isPanel(ctx) {
			link, err := signed.link(ctx)
			if err != nil {
				return nil, err
			}
			clearable, err := s.clears(ctx, record)
			if err != nil {
				return nil, err
			}
			value.URL, value.Clearable = &link, &clearable
		}
		values[at] = value
	}

	return values, nil
}

// Check refuses what the save can't write: a signature over another, one
// that nobody accepted, a clear by a user who may not, and a write that comes
// from no form of the panel.
func (s *Signature[M]) Check(ctx context.Context, record *M, value *Value, check *form.Check) error {
	var held *Signed
	if record != nil {
		var err error
		if held, err = s.Find(ctx, record); err != nil {
			return err
		}
	}
	problem, err := s.refusal(ctx, record, held, value)
	if err != nil {
		return err
	}
	if problem == "" && value != nil && value.Upload != "" {
		upload, err := check.Upload(ctx, value.Upload)
		if err != nil {
			return err
		}
		if upload == nil {
			problem = lang.Get(ctx, "The signature's upload is gone. Sign again.")
		}
	}

	return refused(check.Field, problem)
}

// Abilities returns the ability of ClearableFor, which the panel lists.
func (s *Signature[M]) Abilities() []*form.RelatedAbility[M] {
	if s.clearableFor == nil {
		return nil
	}

	return []*form.RelatedAbility[M]{s.clearableFor}
}

// Version returns what of value versions the edit page: neither a link,
// which each read signs again, nor who reads it.
func (s *Signature[M]) Version(value *Value) any {
	if value == nil || value.ID == 0 {
		return value
	}

	return &Value{ID: value.ID, Signer: value.Signer}
}

// Save signs record, or clears its signature for nil or before another.
func (s *Signature[M]) Save(ctx context.Context, record *M, value *Value, save *form.Save) (*form.Change, error) {
	// Another request may have signed or cleared since the check.
	held, err := firstOf(ctx, s.of(record).LockForUpdate())
	if err != nil {
		return nil, err
	}
	problem, err := s.refusal(ctx, record, held, value)
	if err != nil {
		return nil, err
	}
	if problem != "" {
		return nil, refused(save.Field, problem)
	}
	if value == nil && held == nil || value != nil && value.ID != 0 {
		return nil, nil
	}
	var change form.Change
	if held != nil {
		if err := remove(ctx, held); err != nil {
			return nil, err
		}
		change.Old = held.Signer
	}
	if value != nil {
		upload, err := save.Upload(ctx, value.Upload)
		if err != nil {
			return nil, err
		}
		signed, err := s.store(ctx, record, value, upload, save.Field, save.OnRollback)
		if err != nil {
			return nil, err
		}
		change.New = signed.Signer
	}

	return &change, nil
}

// store signs record with value, whose problems are ruled out, and names
// field where another request signed it first.
func (s *Signature[M]) store(ctx context.Context, record *M, value *Value, upload *form.Upload, field string, onRollback func(undo func(ctx context.Context))) (*Signed, error) {
	signed := &Signed{
		RecordType: model.MorphName[M](),
		RecordID:   fmt.Sprint(keyOf(record)),
		Name:       s.name,
		Signer:     strings.TrimSpace(value.Signer),
		Method:     value.Method,
	}
	if s.statement != nil {
		signed.Statement = new(s.statement.Message(ctx))
	}
	if err := store(ctx, signed, upload); err != nil {
		if db.IsUniqueViolation(err) {
			return nil, refused(field, lang.Get(ctx, "The record is already signed."))
		}
		return nil, err
	}
	onRollback(removePicture(*signed))

	return signed, nil
}

func (s *Signature[M]) clears(ctx context.Context, record *M) (bool, error) {
	if s.clearableFor == nil {
		return false, nil
	}

	return s.clearableFor.Allows(ctx, record)
}

// refusal returns why the save can't leave record with value, or "".
func (s *Signature[M]) refusal(ctx context.Context, record *M, held *Signed, value *Value) (string, error) {
	if value == nil && held == nil {
		return "", nil
	}
	if held != nil && value != nil && value.ID == held.ID {
		if value.Signer == held.Signer && value.Upload == "" {
			return "", nil
		}
		return lang.Get(ctx, "The record is already signed."), nil
	}
	if !isPanel(ctx) {
		return lang.Get(ctx, "Only a form of the panel signs a record or clears its signature."), nil
	}
	if held != nil {
		clears, err := s.clears(ctx, record)
		switch {
		case err != nil:
			return "", err
		case !clears && value == nil:
			return lang.Get(ctx, "You may not clear this signature."), nil
		case !clears:
			return lang.Get(ctx, "The record is already signed."), nil
		}
	}
	switch {
	case value == nil:
		return "", nil
	case value.ID != 0:
		return lang.Get(ctx, "The signature isn't the one that the record holds."), nil
	}

	return problemOf(ctx, value), nil
}

// problemOf returns what is wrong with a new signature, or "".
func problemOf(ctx context.Context, value *Value) string {
	signer := strings.TrimSpace(value.Signer)
	switch {
	case value.Method != Drawn && value.Method != Typed, value.Upload == "":
		return lang.Get(ctx, "Accept the signature first, or clear the name and the box.")
	case signer == "", utf8.RuneCountInString(signer) > longestSigner:
		return lang.Get(ctx, "Type the signer's name, in at most 255 characters.")
	}

	return ""
}

// accepted is the rule of an action's input, whose signature the signer
// accepted.
type accepted struct{}

func (accepted) Validate(ctx context.Context, field validation.Field) error {
	bound, _ := field.Bound()
	value, ok := bound.(Value)
	if !ok {
		return nil
	}
	if problem := problemOf(ctx, &value); problem != "" {
		return field.Fail(problem)
	}

	return nil
}

// isPanel reports whether the request comes from the panel's own pages, where
// a user may act as another.
func isPanel(ctx context.Context) bool {
	kind := halogen.OriginOf(ctx).Kind

	return kind == "" || kind == schema.ActivityOriginKindImpersonation
}

func refused(field, problem string) error {
	if problem == "" {
		return nil
	}
	var invalid validation.Errors
	invalid.Add(field, problem)

	return &web.InputError{Fields: invalid}
}

// images is the signature as an image column loads it.
type images[M any] struct{ signature *Signature[M] }

// Load returns the picture of each of records.
func (i images[M]) Load(ctx context.Context, records []*M) ([][]schema.NamedImage, error) {
	held, err := i.signature.held(ctx, records)
	if err != nil {
		return nil, err
	}
	loaded := make([][]schema.NamedImage, len(records))
	for at, record := range records {
		signed, ok := held[fmt.Sprint(keyOf(record))]
		if !ok {
			continue
		}
		link, err := signed.link(ctx)
		if err != nil {
			return nil, err
		}
		loaded[at] = []schema.NamedImage{{Name: signed.Signer, URL: &link}}
	}

	return loaded, nil
}

func (s *Signature[M]) pad(field *form.CustomField) *form.CustomField {
	field.Uploads(form.NewFileRules().Image().AcceptedFileTypes("image/png").MaxSize(maxKilobytes)).
		PropsFunc(func(ctx context.Context) (any, error) {
			return padProps{Statement: s.statement, reader: readerOf(ctx), Labels: writtenLabels()}, nil
		})
	if s.label != nil {
		field.Label(*s.label)
	}

	return field
}
