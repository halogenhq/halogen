package documents

import (
	"bytes"
	"context"
	"io"
	"slices"
	"strings"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/lang"
	"go.laravel.com/str"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
)

// What a request makes before a browser or a proxy gives up on it.
const largestSelection = 50

// KeyInput is which of a record's documents the user chose.
type KeyInput struct {
	// Key is one of the document's KeysFunc, or "" for a document without
	// them.
	Key string `json:"key"`
}

// EmailInput is what the dialog of NewEmailAction asks.
type EmailInput struct {
	// Key is KeyInput's.
	Key string `json:"key"`
	// To is the address that the document goes to.
	To string `json:"to"`
}

// NewOpenAction returns the record action that opens a record's document over
// the page, open-invoice: the kept file, which the first opening makes, or else
// one made from the record as it is.
//
// It panics, as the other actions' constructors do, over a document whose
// definition misses what the action needs, so that the application fails to
// start.
func NewOpenAction[M any, U auth.Authenticatable](document Document[M, U]) *action.RecordAction[M, U, KeyInput] {
	return action.NewRecordAction(openAction[M, U]{must(document)})
}

// NewOpenBulkAction returns the toolbar action that opens the documents of a
// selection in one file, open-selected-invoice, in the order of the list.
func NewOpenBulkAction[M any, U auth.Authenticatable](document Document[M, U]) *action.BulkAction[M, U, KeyInput] {
	return action.NewBulkCollectionAction(openBulkAction[M, U]{must(document)})
}

// NewEmailAction returns the record action that emails a record's document,
// email-invoice, to the address that its dialog opens with or another.
func NewEmailAction[M any, U auth.Authenticatable](document Document[M, U]) *action.RecordAction[M, U, EmailInput] {
	s := must(document)
	if s.definition.mail == nil {
		panic(errNoMail(s.definition))
	}

	return action.NewRecordAction(emailAction[M, U]{s})
}

// NewEmailBulkAction returns the toolbar action that emails the documents of a
// selection, email-selected-invoice, each to its own record's address. A
// record without one is skipped.
func NewEmailBulkAction[M any, U auth.Authenticatable](document Document[M, U]) *action.BulkAction[M, U, KeyInput] {
	s := must(document)
	if s.definition.mail == nil {
		panic(errNoMail(s.definition))
	}
	if s.definition.recipient == nil {
		panic(s.definition.problem("is emailed to a selection, and has no RecipientFunc"))
	}

	return action.NewBulkAction(emailBulkAction[M, U]{s})
}

// NewRemakeAction returns the record action that makes another version of a
// record's kept document, remake-invoice, and leaves the older ones on the
// Documents page.
func NewRemakeAction[M any, U auth.Authenticatable](document Document[M, U]) *action.RecordAction[M, U, KeyInput] {
	s := must(document)
	if !s.definition.kept {
		panic(s.definition.problem("keeps no file, and each opening makes it again: call Kept, or leave NewRemakeAction out"))
	}

	return action.NewRecordAction(remakeAction[M, U]{s})
}

func must[M, U any](document Document[M, U]) *source[M, U] {
	s, err := sourceOf(document)
	if err != nil {
		panic(err)
	}

	return s
}

// named gives an action of the document its name, and its ability that of the
// document, since every document's actions have the same types.
func named[M, I any](d *action.Definition[M, I], prefix, id string) *action.Definition[M, I] {
	name := prefix + "-" + id

	return d.Name(name).AbilityOwner(str.Studly(name)).WithoutDatabaseTransactions()
}

func (s *source[M, U]) authorizeChanges(ctx context.Context, user *U, record *M) error {
	if changes, ok := s.document.(ChangesAuthorizer[M, U]); ok {
		return changes.AuthorizeChanges(ctx, user, record)
	}

	return s.document.Authorize(ctx, user, record)
}

// askKey has the action's modal ask for the key, for a document that has keys.
func askKey[M, U any](s *source[M, U], d *action.Definition[M, KeyInput]) *action.Definition[M, KeyInput] {
	if s.definition.keys == nil {
		return d
	}

	return d.Schema(func(in *KeyInput) []form.Component { return []form.Component{s.keyField(&in.Key)} })
}

// The keys are read as the modal opens, since the months of a statement pass
// while the application runs.
func (s *source[M, U]) keyField(field *string) *form.Select {
	keys := s.definition.keys

	return form.NewSelect(field).
		Label(s.definition.keysLabel).
		Required().
		DefaultFunc(s.firstKey).
		SearchResultsFunc(func(ctx context.Context, search string) ([]schema.SelectOption, error) {
			options, err := keys(ctx)
			search = strings.ToLower(search)
			options = slices.DeleteFunc(slices.Clone(options), func(option schema.SelectOption) bool {
				return !strings.Contains(strings.ToLower(option.Label), search)
			})

			return options[:min(len(options), 50)], err
		}).
		OptionLabelsFunc(func(ctx context.Context, values []string) ([]schema.SelectOption, error) {
			options, err := keys(ctx)

			return slices.DeleteFunc(slices.Clone(options), func(option schema.SelectOption) bool {
				return !slices.Contains(values, option.Value)
			}), err
		})
}

func (s *source[M, U]) firstKey(ctx context.Context) (string, error) {
	if s.definition.keys == nil {
		return "", nil
	}
	options, err := s.definition.keys(ctx)
	if err != nil || len(options) == 0 {
		return "", err
	}

	return options[0].Value, nil
}

type openAction[M any, U auth.Authenticatable] struct{ *source[M, U] }

func (a openAction[M, U]) Definition(d *action.Definition[M, KeyInput]) *action.Definition[M, KeyInput] {
	return askKey(a.source, named(d, "open", a.definition.id).Label(a.definition.label).Icon(a.definition.icon).Openable())
}

func (a openAction[M, U]) Authorize(ctx context.Context, user *U, record *M) error {
	return a.document.Authorize(ctx, user, record)
}

func (a openAction[M, U]) Handle(ctx context.Context, record *M, user *U, input KeyInput) (*action.Result, error) {
	madeBy, err := halogen.UserNameOf(ctx, user)
	if err != nil {
		return nil, err
	}

	return answer(ctx)(a.file(ctx, record, input.Key, &madeBy)), nil
}

type openBulkAction[M any, U auth.Authenticatable] struct{ *source[M, U] }

func (a openBulkAction[M, U]) Definition(d *action.Definition[M, KeyInput]) *action.Definition[M, KeyInput] {
	d = named(d, "open-selected", a.definition.id).
		Label(a.definition.plural()).
		Icon(a.definition.icon).
		Openable().
		DeselectRecordsAfterCompletion()
	if a.definition.queued {
		d = d.Queued()
	}

	return askKey(a.source, d)
}

func (a openBulkAction[M, U]) Authorize(ctx context.Context, user *U, record *M) error {
	return a.document.Authorize(ctx, user, record)
}

func (a openBulkAction[M, U]) Handle(ctx context.Context, records []*M, user *U, input KeyInput) (*action.Result, error) {
	if !a.definition.queued && len(records) > largestSelection {
		return action.Danger(lang.Get(ctx, "Select at most :count records at once.", "count", largestSelection)), nil
	}
	madeBy, err := halogen.UserNameOf(ctx, user)
	if err != nil {
		return nil, err
	}

	return answer(ctx)(a.together(ctx, records, input.Key, &madeBy)), nil
}

type emailAction[M any, U auth.Authenticatable] struct{ *source[M, U] }

func (a emailAction[M, U]) Definition(d *action.Definition[M, EmailInput]) *action.Definition[M, EmailInput] {
	return named(d, "email", a.definition.id).
		Label(a.definition.emailLabel).
		Icon(schema.IconMail).
		Schema(func(in *EmailInput) []form.Component {
			to := emailField(&in.To)
			if a.definition.keys == nil {
				return []form.Component{to}
			}

			return []form.Component{a.keyField(&in.Key), to}
		}).
		FillFunc(func(ctx context.Context, record *M) (EmailInput, error) {
			key, err := a.firstKey(ctx)
			input := EmailInput{Key: key}
			if a.definition.recipient != nil {
				input.To = a.definition.recipient(record)
			}

			return input, err
		})
}

func (a emailAction[M, U]) Authorize(ctx context.Context, user *U, record *M) error {
	return a.authorizeChanges(ctx, user, record)
}

func (a emailAction[M, U]) Handle(ctx context.Context, record *M, user *U, input EmailInput) (*action.Result, error) {
	sentBy, err := halogen.UserNameOf(ctx, user)
	if err != nil {
		return nil, err
	}
	if err := a.email(ctx, record, input.Key, input.To, &sentBy); err != nil {
		return notSent(ctx, err), nil
	}

	return onItsWay(ctx, input.To)
}

type emailBulkAction[M any, U auth.Authenticatable] struct{ *source[M, U] }

func (a emailBulkAction[M, U]) Definition(d *action.Definition[M, KeyInput]) *action.Definition[M, KeyInput] {
	d = named(d, "email-selected", a.definition.id).
		Label(a.definition.emailLabel).
		Icon(schema.IconMail).
		RequiresConfirmation().
		ModalDescription("Each one goes to the address of its own record.").
		DeselectRecordsAfterCompletion()
	if a.definition.queued {
		d = d.Queued()
	}

	return askKey(a.source, d)
}

func (a emailBulkAction[M, U]) Authorize(ctx context.Context, user *U, record *M) error {
	return a.authorizeChanges(ctx, user, record)
}

func (a emailBulkAction[M, U]) Handle(ctx context.Context, record *M, user *U, input KeyInput) error {
	recipient := a.definition.recipient(record)
	if strings.TrimSpace(recipient) == "" {
		return action.Skip(lang.Get(ctx, "no email address"))
	}
	sentBy, err := halogen.UserNameOf(ctx, user)
	if err != nil {
		return err
	}

	if err := a.email(ctx, record, input.Key, recipient, &sentBy); err != nil {
		return err
	}

	return logSent(ctx, recipient)
}

type remakeAction[M any, U auth.Authenticatable] struct{ *source[M, U] }

func (a remakeAction[M, U]) Definition(d *action.Definition[M, KeyInput]) *action.Definition[M, KeyInput] {
	return askKey(a.source, named(d, "remake", a.definition.id).
		Label(a.definition.remakeLabel).
		Icon(schema.IconRefreshCw).
		RequiresConfirmation().
		ModalDescription("It is made from the record as it is, and opens from then on. The older file stays."))
}

func (a remakeAction[M, U]) Authorize(ctx context.Context, user *U, record *M) error {
	return a.authorizeChanges(ctx, user, record)
}

func (a remakeAction[M, U]) Handle(ctx context.Context, record *M, user *U, input KeyInput) (*action.Result, error) {
	madeBy, err := halogen.UserNameOf(ctx, user)
	if err != nil {
		return nil, err
	}
	if _, err := a.remake(ctx, record, input.Key, &madeBy); err != nil {
		return notMade(ctx, err), nil
	}

	return action.Success(lang.Get(ctx, "The document is made again.")), nil
}

func emailField(field *string) *form.TextInput {
	return form.NewTextInput(field).Label("Email address").Email().Required().MaxLength(255)
}

// file returns the document's file: the kept one, or one made now.
func (s *source[M, U]) file(ctx context.Context, record *M, key string, madeBy *string) (*made, error) {
	if !s.definition.kept {
		return s.printed(ctx, record, key)
	}
	kept, err := s.keep(ctx, record, key, madeBy)
	if err != nil {
		return nil, err
	}

	return contentsOf(ctx, kept)
}

// together makes one document after another, since a browser prints each with
// its own memory.
func (s *source[M, U]) together(ctx context.Context, records []*M, key string, madeBy *string) (*made, error) {
	files := make([][]byte, 0, len(records))
	for _, record := range records {
		file, err := s.file(ctx, record, key, madeBy)
		if err != nil || len(records) == 1 {
			return file, err
		}
		files = append(files, file.bytes)
	}
	merged, err := merge(ctx, files)
	if err != nil {
		return nil, err
	}

	return &made{name: fileName(s.definition.plural().Message(ctx)), bytes: merged}, nil
}

func (s *source[M, U]) email(ctx context.Context, record *M, key, recipient string, sentBy *string) error {
	kept, err := s.keep(ctx, record, key, sentBy)
	if err != nil {
		return err
	}

	return s.send(ctx, record, kept, recipient, sentBy)
}

func contentsOf(ctx context.Context, kept *KeptDocument) (*made, error) {
	contents, err := kept.Contents(ctx)
	if err != nil {
		return nil, err
	}

	return &made{name: kept.Name, bytes: contents}, nil
}

// answer returns what answers a run with the file that it made. A browser that
// can't print is the operator's to mend, and the user's page stays as it is.
func answer(ctx context.Context) func(file *made, err error) *action.Result {
	return func(file *made, err error) *action.Result {
		if err != nil {
			return notMade(ctx, err)
		}

		return action.Download(file.name, func(w io.Writer) error {
			_, err := io.Copy(w, bytes.NewReader(file.bytes))

			return err
		})
	}
}

func notMade(ctx context.Context, err error) *action.Result {
	laravel.Report(ctx, err)

	return action.Danger(lang.Get(ctx, "The document couldn't be opened. Try again, or tell an administrator."))
}

func onItsWay(ctx context.Context, recipient string) (*action.Result, error) {
	if err := logSent(ctx, recipient); err != nil {
		return nil, err
	}

	return action.Success(lang.Get(ctx, "The email is on its way.")), nil
}

// logSent has the activity log say to whom the email went.
func logSent(ctx context.Context, recipient string) error {
	return action.Changed(ctx, action.NewChange("recipient", "Email address", nil, recipient))
}

func notSent(ctx context.Context, err error) *action.Result {
	laravel.Report(ctx, err)

	return action.Danger(lang.Get(ctx, "The email couldn't be sent. Try again, or tell an administrator."))
}
