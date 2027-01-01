package signature

import (
	"cmp"
	"context"
	"errors"
	"fmt"
	"path"
	"reflect"
	"strings"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/storage"
	"go.laravel.com/str"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
)

// linkLifetime is how long a picture's link works, as a private
// FileUpload's does.
const linkLifetime = 30 * time.Minute

// SigningMethod is how somebody signed.
type SigningMethod string

const (
	// Drawn is a signature drawn in the box.
	Drawn SigningMethod = "drawn"
	// Typed is a typed name that the signer took for their signature.
	Typed SigningMethod = "typed"
)

// Signed is a signature that a record holds, a row of halogen_signatures.
// [model.Delete] deletes its picture too, once the transaction commits.
type Signed struct {
	ID         int64  `json:"id"`
	RecordType string `json:"record_type"`
	RecordID   string `json:"record_id"`
	// Name is the signature's name among the record's own, such as receipt.
	Name   string        `json:"name"`
	Signer string        `json:"signer"`
	Method SigningMethod `json:"method"`
	// Statement is what the signer agreed to, in the words that they read.
	Statement *string `json:"statement"`
	Disk      string  `json:"-"`
	Path      string  `json:"-"`
	// CollectedBy is the ID of the user who was signed in on the device, or of
	// the one who acted as them.
	CollectedBy *string   `json:"collected_by"`
	SignedAt    time.Time `json:"signed_at"`
}

// TableName returns the table that the application's migration makes.
func (Signed) TableName() string { return "halogen_signatures" }

// Deleting deletes the picture once the transaction commits.
func (s *Signed) Deleting(ctx context.Context) error {
	disk, file := s.Disk, s.Path

	return db.AfterCommit(ctx, func(ctx context.Context) error { return storage.Use(disk).Delete(ctx, file) })
}

// Picture returns the bytes of the picture, a PNG of dark ink on white, such
// as for a PDF or an email.
func (s *Signed) Picture(ctx context.Context) ([]byte, error) {
	return storage.Use(s.Disk).Get(ctx, s.Path)
}

func (s *Signed) link(ctx context.Context) (string, error) {
	return storage.Use(s.Disk).TemporaryURL(ctx, s.Path, linkLifetime)
}

// remove deletes signed, which another request may have deleted already.
func remove(ctx context.Context, signed *Signed) error {
	if err := model.Delete(ctx, signed); !db.IsNotFound(err) {
		return err
	}

	return nil
}

func keyOf[M any](record *M) any { return model.Keys([]M{*record})[0] }

func signaturesOf[M any](record *M) *model.Builder[Signed] {
	return model.Query[Signed]().WhereEq("record_type", model.MorphName[M]()).WhereEq("record_id", keyOf(record))
}

// keyColumn returns the column of M's key.
func keyColumn[M any]() string {
	field, err := model.KeyField(reflect.TypeFor[M]())
	if err != nil {
		return "id"
	}
	if name, _, _ := strings.Cut(field.Tag.Get("db"), ","); name != "" && name != "-" {
		return name
	}

	return db.ColumnName(field.Name)
}

// pictures is where the pictures of new signatures go. Each signature's row
// says where its own is.
type pictures struct {
	disk      string
	directory string
}

// store keeps upload as the picture of signed, and then its row. A row that
// the table refuses leaves no picture.
func store(ctx context.Context, signed *Signed, upload *form.Upload) (err error) {
	to := laravel.ServicesOf[*pictures](ctx)
	signed.Disk, signed.Path = to.disk, path.Join(to.directory, str.Random(40)+".png")
	signed.SignedAt = date.Now(ctx).UTC()
	if user := cmp.Or(halogen.OriginOf(ctx).Impersonator, auth.ID(ctx)); user != "" {
		signed.CollectedBy = &user
	}
	file, err := upload.Open(ctx)
	if err != nil {
		return err
	}
	defer func() { err = errors.Join(err, file.Close()) }()
	if err := storage.Use(signed.Disk).WriteStream(ctx, signed.Path, file); err != nil {
		return fmt.Errorf("the disk %s takes no picture of a signature: %w", signed.Disk, err)
	}
	// In a transaction of its own, which an engine takes back alone.
	if err := db.Transaction(ctx, func(ctx context.Context) error { return model.Create(ctx, signed) }); err != nil {
		return errors.Join(err, storage.Use(signed.Disk).Delete(ctx, signed.Path))
	}

	return nil
}

// removePicture deletes the picture that a write which rolled back leaves.
func removePicture(signed Signed) func(ctx context.Context) {
	return func(ctx context.Context) {
		if err := storage.Use(signed.Disk).Delete(ctx, signed.Path); err != nil {
			laravel.Report(ctx, err)
		}
	}
}
