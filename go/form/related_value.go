package form

import (
	"context"
	"fmt"
	"reflect"

	"go.laravel.com/auth"
	"go.laravel.com/storage"
	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/files"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/internal/signature"
	"halogenhq.dev/halogen/internal/users"
	"halogenhq.dev/halogen/schema"
)

// RelatedValue is a field's value that rows outside the record's own hold,
// such as a media collection's files or a type of tags, which a plugin keeps
// in tables of its own, over records of the model M, whose field of type V no
// column holds. [NewRelatedCustomField] takes it.
//
// The field is the form's: its rules, its visibility, EditableFor, HiddenOn
// and its conditions decide what reaches a [RelatedChecker]'s Check and Save,
// as they do a column's. A save checks it with the field's rules and writes
// it after the record's row, inside the save's transaction, on create and
// edit, in a relation manager's modals and through the HTTP API and the MCP
// server, and its error rolls the whole save back, a web.InputError as the
// field's errors.
type RelatedValue[M, V any] interface {
	// Load returns the value of each of records, in their order.
	Load(ctx context.Context, records []*M) ([]V, error)
	// Save writes value beside record, and returns its change for the
	// activity log when it changed, with what a reader recognizes, such as
	// the tags' names rather than their keys.
	Save(ctx context.Context, record *M, value V, save *Save) (*Change, error)
}

// RelatedChecker is a [RelatedValue] over records of the model M, of type V,
// that checks the whole value that a save writes, beside the field's own
// rules, before the save writes anything and on a Precognition request too:
// such as that each key that it keeps is one of the field's, that each
// upload that it names waits for it, or that each item that it names
// belongs to the record rather than to another. A value without it passes
// whatever its field's rules pass.
type RelatedChecker[M, V any] interface {
	// Check checks value beside record, the record that an edit changes, or
	// nil on create. An edit's record is the one that its save writes, read
	// again with its row locked once the save opens its transaction. It
	// returns a web.InputError that names an item by its place, as photos.1,
	// which the save answers as the form's errors. Any other error fails the
	// save.
	Check(ctx context.Context, record *M, value V, check *Check) error
}

// RelatedVersioner is a [RelatedValue] of type V that says what of its value
// versions the record's edit page, which a save from that page compares
// with what the save reads. A value without it versions the whole value
// that Load gives: one that changes on each read, such as a signed URL that
// expires, would have a save a few seconds later taken for one that another
// save overtook.
type RelatedVersioner[V any] interface {
	// Version returns what of value changes with the value's rows alone,
	// such as their keys and their order, as it encodes to JSON. A record
	// whose value is V's zero value versions it as it encodes.
	Version(value V) any
}

// RelatedSearcher is a [RelatedValue] that offers options, which Search
// finds as the user types and Labels names, through the field's options
// route, behind the field's visibility and the user's ability to write it.
type RelatedSearcher interface {
	// Search returns the options whose labels match search, a page at a
	// time, with % and _ taken as letters.
	Search(ctx context.Context, search string) ([]schema.SelectOption, error)
	// Labels returns the options of keys, which the form holds outside the
	// page of options that it searched.
	Labels(ctx context.Context, keys []string) ([]schema.SelectOption, error)
}

// RelatedOptioner is a [RelatedValue] over records of the model M that
// offers options for each record and request, which
// [NewRelatedCheckboxList] shows: such as the abilities that a role may
// hold, grouped by what they guard, and disabled where the user doesn't hold
// them. The page loads them through the field-options endpoint, and a save
// checks its value against them before a [RelatedChecker]'s Check: a value
// that is neither an option nor held by the record, or a disabled option
// that the record doesn't hold, is the field's error. A value that leaves
// out a disabled option that the record holds reaches Check and Save as
// sent.
type RelatedOptioner[M any] interface {
	// Options returns the options for record, the record that the page
	// shows with its value loaded, or nil on create, to the user and in the
	// locale of ctx, with their labels in words. Groups and options keep the
	// order given.
	Options(ctx context.Context, record *M) (schema.CheckboxListOptions, error)
}

// RelatedReplicator is a [RelatedValue] over records of the model M that the
// copy of a record that an action.ReplicateAction makes takes too. A value
// without it stays the source's own, as one whose rows can't be shared, such
// as files, would.
type RelatedReplicator[M any] interface {
	// Replicate gives replica, which a ReplicateAction made of source, the
	// value that source holds, in the replica's save and transaction, once
	// its row and its related values are written.
	Replicate(ctx context.Context, source, replica *M, save *Save) error
}

// RelatedImporter is a [RelatedValue] of type V that an import's column
// writes. The panel's Register refuses an import column of a field whose
// value can't.
type RelatedImporter[V any] interface {
	// Import returns the value that cell, the text of a row's cell, writes,
	// which the save then checks and writes as any other. It reads a blank
	// cell too, unless the column ignores blank ones. A web.InputError fails
	// the row with its messages, and any other error as the save's would.
	Import(ctx context.Context, cell string) (V, error)
}

// RelatedAuthorizer is a [RelatedValue] over records of the model M that
// asks abilities over the record, such as who may clear a signature. The
// panel lists those that package ability declares among its resource's.
type RelatedAuthorizer[M any] interface {
	// Abilities returns the abilities that the value asks.
	Abilities() []*RelatedAbility[M]
}

// RelatedAbility is an ability over a record of the model M that a
// [RelatedAuthorizer] asks, which a plugin's setter takes as a field's
// VisibleFor takes one without a record.
type RelatedAbility[M any] struct {
	check func(ctx context.Context, record *M) error
	named *users.Named
}

// NewRelatedAbility returns the ability that ability, a policy's function
// over a record, decides:
//
//	func (s *Signature[M]) ClearableFor[U any, A ~func(*M) auth.Ability[U]](ability A) *Signature[M] {
//		s.clearableFor = form.NewRelatedAbility(ability)
//
//		return s
//	}
//
// The panel's AuthorizeFunc hooks answer one that ability.NewRecord
// declares. A plain function has no name, and runs as it is written.
func NewRelatedAbility[M, U any, A ~func(record *M) auth.Ability[U]](ability A) *RelatedAbility[M] {
	check, named := users.RecordOf(ability)

	return &RelatedAbility[M]{check: check, named: named}
}

// Allows reports whether the user on ctx has the ability over record, as the
// panel checks its own: the hooks answer first, then the policy. A guest has
// none.
func (a *RelatedAbility[M]) Allows(ctx context.Context, record *M) (bool, error) {
	return users.Check(func(ctx context.Context) error { return a.check(ctx, record) }).Allows(ctx)
}

// A RelatedValue may also have a Problems() []string method, which says what
// it can't work with, such as a model whose key isn't an integer, and which
// the panel's Register returns with the resource and the field.

// Check is what a [RelatedChecker] checks a save's value for. The context
// carries the user who saves.
type Check struct {
	// Field is the field's name, which an error of one of the value's
	// items starts with, as in photos.1.
	Field string
	// Creates is whether the save creates the record.
	Creates bool

	upload func(ctx context.Context, token string) (files.Token, bool, error)
}

// Upload returns the file that token names, which the user uploaded for the
// field through the panel's upload route, in this session and within its
// day, and which passes the rules of the field's [CustomField.Uploads]. It
// returns nil for any other token, such as another field's or another
// session's, and for every token in an import, which has no session: the
// value then adds its own error at the item's place. It takes nothing, as
// [Save.Upload] does once the save writes.
func (c *Check) Upload(ctx context.Context, token string) (*Upload, error) {
	if c.upload == nil {
		return nil, nil
	}
	found, ok, err := c.upload(ctx, token)
	if err != nil || !ok {
		return nil, err
	}

	return &Upload{token: found}, nil
}

// Save is what a [RelatedValue] writes its value for. The context carries the
// user who saves.
type Save struct {
	// Field is the field's name, which an error of one of the value's
	// items starts with, as in tags.2.
	Field string
	// Created is whether the save created the record.
	Created bool

	onRollback func(undo func(ctx context.Context))
	upload     func(ctx context.Context, token string) (files.Token, error)
}

// OnRollback runs undo once the save's transaction has rolled back, as after
// a later field's error, when the request or the job that saves finishes, so
// that the value removes what it wrote that the transaction doesn't hold,
// such as a media's file on its disk. A save without a transaction never runs
// it. The save has ended by then, so undo reports its own errors with
// laravel.Report, and a panic in it is reported too.
func (s *Save) OnRollback(undo func(ctx context.Context)) {
	if s.onRollback != nil && undo != nil {
		s.onRollback(undo)
	}
}

// Upload takes the file that token names, which the user uploaded for the
// field through the panel's upload route, in this session and within its
// day, and which still passes the rules of the field's
// [CustomField.Uploads]. The panel deletes the upload once the save commits,
// and keeps it when the save rolls back, for the user to save again. A token
// that names no such file, such as another field's, another session's or
// any in an import or a replica, is a web.InputError under the field.
func (s *Save) Upload(ctx context.Context, token string) (*Upload, error) {
	if s.upload == nil {
		var invalid validation.Errors
		invalid.Add(s.Field, messages.Attribute(messages.Message(ctx, "validation.in"), s.Field))
		return nil, &web.InputError{Fields: invalid}
	}
	found, err := s.upload(ctx, token)
	if err != nil {
		return nil, err
	}

	return &Upload{token: found}, nil
}

// Upload is a file that the user uploaded through the panel's upload route
// for a [RelatedValue]'s field, or for a custom field of an action's modal,
// which the field's value names by the token that the route answered.
// [Check.Upload] finds it, and [Save.Upload] and [TakeUpload] take it.
type Upload struct {
	token files.Token
}

// TakeUpload takes the file that token names, which the user uploaded in the
// modal of the running action through a custom field with
// [CustomField.Uploads]:
//
//	func (SignForDelivery) Handle(ctx context.Context, o *models.Order, _ *models.User, in SignInput) (*action.Result, error) {
//		signature, err := form.TakeUpload(ctx, in.Signature)
//		if err != nil {
//			return nil, err
//		}
//		...
//	}
//
// Store the file elsewhere: the panel deletes its upload once the run
// succeeds, and keeps it when the run fails, for the user to run the action
// again. A token that names no file that waits for a field of this modal,
// such as another action's or another session's, is a web.InputError under
// the field. Outside a run whose modal has such a field, TakeUpload fails.
func TakeUpload(ctx context.Context, token string) (*Upload, error) {
	found, err := bind.UploadOf(ctx, token)
	if err != nil {
		return nil, err
	}

	return &Upload{token: found}, nil
}

// Name returns the file's name on the user's device.
func (u *Upload) Name() string {
	return u.token.Name
}

// Open opens the file as a stream, with its size and MIME type, which never
// holds the whole file in memory. The caller closes it.
func (u *Upload) Open(ctx context.Context) (*storage.File, error) {
	return files.Storage{Disk: u.token.Disk}.Use(ctx).ReadStream(ctx, u.token.Path)
}

// Change is a [RelatedValue]'s change, which the activity log shows: what the
// value held before the save and after it, in what a reader recognizes.
type Change struct {
	Old, New any
}

// NewRelatedCustomField returns a field that the component registered as
// component draws, over field, a pointer to a field of the probe that no
// column holds, tagged db:"-", whose value value loads and saves in rows of
// its own: the field of a plugin's media collection.
//
//	form.NewRelatedCustomField[models.Meetup](&m.Photos, "PhotoAlbum", photos)
func NewRelatedCustomField[M, V any](field *V, component string, value RelatedValue[M, V]) *CustomField {
	c := NewCustomField(field, component)
	c.column = func(probe *bind.Probe) (bind.Field, error) { return probe.ResolveRelated(field) }
	c.related = relatedOf[M, V]{value}
	if searcher, ok := value.(RelatedSearcher); ok {
		c.search = searcher
	}
	c.relatedProblems = relatedOf[M, V]{value}.problems

	return c
}

// searchedBy returns what finds the options of a field over searcher, and what names those of the values that it holds.
func searchedBy(searcher RelatedSearcher) (func(ctx context.Context, query bind.OptionsQuery) ([]schema.SelectOption, error), func(ctx context.Context, base rows.Rows, values []string) ([]schema.SelectOption, error)) {
	find := func(ctx context.Context, query bind.OptionsQuery) ([]schema.SelectOption, error) {
		return searcher.Search(ctx, query.Search)
	}
	name := func(ctx context.Context, _ rows.Rows, values []string) ([]schema.SelectOption, error) {
		return searcher.Labels(ctx, values)
	}

	return find, name
}

// relatedOf erases a RelatedValue over the model M for the engine.
type relatedOf[M, V any] struct {
	value RelatedValue[M, V]
}

// problems returns what the value can't work with, a nil ability among it.
func (r relatedOf[M, V]) problems() []string {
	var problems []string
	if checked, ok := r.value.(interface{ Problems() []string }); ok {
		problems = checked.Problems()
	}
	record, value := reflect.TypeFor[M]().String(), reflect.TypeFor[V]().String()
	for _, problem := range []string{
		signature.Mismatch[RelatedAuthorizer[M]](r.value, "Abilities() []*form.RelatedAbility["+record+"]"),
		signature.MismatchOfShared[RelatedChecker[M, V]](r.value, "Check(ctx context.Context, record *"+record+", value "+value+", check *form.Check) error"),
		signature.MismatchOfShared[RelatedVersioner[V]](r.value, "Version(value "+value+") any"),
		signature.MismatchOfShared[RelatedSearcher](r.value, "Search(ctx context.Context, search string) ([]schema.SelectOption, error)"),
		signature.MismatchOfShared[RelatedSearcher](r.value, "Labels(ctx context.Context, keys []string) ([]schema.SelectOption, error)"),
		signature.MismatchOfShared[RelatedOptioner[M]](r.value, "Options(ctx context.Context, record *"+record+") (schema.CheckboxListOptions, error)"),
		signature.MismatchOfShared[RelatedReplicator[M]](r.value, "Replicate(ctx context.Context, source, replica *"+record+", save *form.Save) error"),
		signature.MismatchOfShared[RelatedImporter[V]](r.value, "Import(ctx context.Context, cell string) ("+value+", error)"),
	} {
		if problem != "" {
			problems = append(problems, "its related value has "+problem)
		}
	}
	for _, ability := range r.Abilities() {
		if err := ability.Problem("its related value"); err != nil {
			problems = append(problems, err.Error())
		}
	}

	return problems
}

func (r relatedOf[M, V]) Abilities() []*users.Named {
	authorizer, ok := r.value.(RelatedAuthorizer[M])
	if !ok {
		return nil
	}
	var named []*users.Named
	for _, ability := range authorizer.Abilities() {
		named = append(named, ability.named)
	}

	return named
}

func (r relatedOf[M, V]) Load(ctx context.Context, records []any) ([]any, error) {
	typed := make([]*M, len(records))
	for i, record := range records {
		model, ok := record.(*M)
		if !ok {
			return nil, fmt.Errorf("halogen: a related value over %T loads a %T", new(M), record)
		}
		typed[i] = model
	}
	values, err := r.value.Load(ctx, typed)
	if err != nil {
		return nil, err
	}
	if len(values) != len(records) {
		return nil, fmt.Errorf("halogen: a related value loaded %d values for %d records", len(values), len(records))
	}
	loaded := make([]any, len(values))
	for i, value := range values {
		loaded[i] = value
	}

	return loaded, nil
}

func (r relatedOf[M, V]) Check(ctx context.Context, record, value any, check bind.RelatedCheck) error {
	checker, ok := r.value.(RelatedChecker[M, V])
	if !ok {
		return nil
	}
	var model *M
	if record != nil {
		if model, ok = record.(*M); !ok {
			return fmt.Errorf("halogen: a related value over %T checks a %T", new(M), record)
		}
	}
	sent, ok := value.(V)
	if !ok {
		return fmt.Errorf("halogen: a related value of %T checks a %T", *new(V), value)
	}

	return checker.Check(ctx, model, sent, &Check{Field: check.Field, Creates: check.Creates, upload: check.Upload})
}

func (r relatedOf[M, V]) Version(value any) (any, bool, error) {
	versioner, ok := r.value.(RelatedVersioner[V])
	if !ok {
		return nil, false, nil
	}
	held, ok := value.(V)
	if !ok {
		return nil, false, fmt.Errorf("halogen: a related value of %T versions a %T", *new(V), value)
	}

	return versioner.Version(held), true, nil
}

func (r relatedOf[M, V]) Save(ctx context.Context, record, value any, save bind.RelatedSave) (*bind.RelatedChange, error) {
	model, ok := record.(*M)
	if !ok {
		return nil, fmt.Errorf("halogen: a related value over %T saves a %T", new(M), record)
	}
	sent, ok := value.(V)
	if !ok {
		return nil, fmt.Errorf("halogen: a related value of %T takes a %T", *new(V), value)
	}
	change, err := r.value.Save(ctx, model, sent, savedIn(save))
	if err != nil || change == nil {
		return nil, err
	}

	return &bind.RelatedChange{Old: change.Old, New: change.New}, nil
}

func (r relatedOf[M, V]) Replicate(ctx context.Context, source, replica any, save bind.RelatedSave) error {
	replicator, ok := r.value.(RelatedReplicator[M])
	if !ok {
		return nil
	}
	from, isSource := source.(*M)
	to, isReplica := replica.(*M)
	if !isSource || !isReplica {
		return fmt.Errorf("halogen: a related value over %T replicates a %T to a %T", new(M), source, replica)
	}

	return replicator.Replicate(ctx, from, to, savedIn(save))
}

func (r relatedOf[M, V]) Imports() bool {
	_, ok := r.value.(RelatedImporter[V])

	return ok
}

func (r relatedOf[M, V]) Import(ctx context.Context, cell string) (any, error) {
	importer, ok := r.value.(RelatedImporter[V])
	if !ok {
		return nil, fmt.Errorf("halogen: a related value of %T takes no import", *new(V))
	}

	return importer.Import(ctx, cell)
}

func savedIn(save bind.RelatedSave) *Save {
	return &Save{Field: save.Field, Created: save.Created, onRollback: save.OnRollback, upload: save.Upload}
}
