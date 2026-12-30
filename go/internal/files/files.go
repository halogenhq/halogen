// Package files is what Halogen's file fields and image columns share: the
// disk that holds their files and the URLs that show them, the rules of each
// upload, the token that stands for an upload until a save takes it, and the
// directory where uploads wait.
package files

import (
	"cmp"
	"context"
	"encoding/hex"
	"errors"
	"fmt"
	"image"
	_ "image/gif"
	_ "image/jpeg"
	_ "image/png"
	"io"
	"io/fs"
	"math"
	"path"
	"strings"
	"sync"
	"time"

	"go.laravel.com/crypt"
	"go.laravel.com/date"
	"go.laravel.com/storage"
	"go.laravel.com/str"
	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"
	"go.laravel.com/web"
	_ "golang.org/x/image/bmp"
	_ "golang.org/x/image/webp"

	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/schema"
)

// TemporaryDirectory is where uploads wait on the panel's files disk until
// a save stores them, each user's in a directory of their own.
const TemporaryDirectory = "halogen-tmp"

// UploadLifetime is how long an upload waits for a save: a token older than
// this is stale, and the prune deletes its file.
const UploadLifetime = 24 * time.Hour

// Links end on a multiple of linkStep. A page that loads again then gets the
// links that it has, and the browser keeps their images.
const (
	linkLifetime = 30 * time.Minute
	linkStep     = 5 * time.Minute
)

func linkEnd(now time.Time) time.Time {
	return now.Add(linkLifetime + linkStep).Truncate(linkStep)
}

func untilLinkEnd(ctx context.Context) time.Duration {
	now := date.Now(ctx)

	return linkEnd(now).Sub(now)
}

const storedNameLength = 40

// Storage is the disk that holds a field's, a column's or an entry's files,
// and whether their URLs are public.
type Storage struct {
	// Disk is the disk's name, or "" for the default disk.
	Disk string
	// Visibility is the files', or "" for the disk's: public for the disk
	// named public, private for any other.
	Visibility schema.FileVisibility
}

// IsPublic reports whether the files have public URLs.
func (s Storage) IsPublic() bool {
	if s.Visibility != "" {
		return s.Visibility == schema.FileVisibilityPublic
	}

	return s.Disk == "public"
}

type viewerKey struct{}

// ForViewer returns a context on which the entries of a record show its private
// files only when canView, asked once for them all, says that the user may view
// the record. On any other context, the caller has asked the policy.
func ForViewer(ctx context.Context, canView func() (bool, error)) context.Context {
	return context.WithValue(ctx, viewerKey{}, sync.OnceValues(canView))
}

// IsShown reports whether an entry on ctx shows the files.
func (s Storage) IsShown(ctx context.Context) (bool, error) {
	canView, ok := ctx.Value(viewerKey{}).(func() (bool, error))
	if !ok || s.IsPublic() {
		return true, nil
	}

	return canView()
}

type relatedKey struct{}

// AskingRelated returns a context on which [ForRelated] asks canView whether
// the user may view a related record. canView gives nil for a model without a
// resource.
func AskingRelated(ctx context.Context, canView func(record any) func() (bool, error)) context.Context {
	return context.WithValue(ctx, relatedKey{}, canView)
}

// ForRelated is [ForViewer] for the entries of record, a related record that a
// page shows beside its own. Without a resource of its own, its files show as
// the page's record's do.
func ForRelated(ctx context.Context, record any) context.Context {
	if related, ok := ctx.Value(relatedKey{}).(func(record any) func() (bool, error)); ok {
		if canView := related(record); canView != nil {
			return ForViewer(ctx, canView)
		}
	}

	return ctx
}

type pathsKey struct{}

type paths int

const (
	pathsOfPrivate paths = iota + 1
	pathsOfAll
)

// ReadingPaths returns a context on which the entries of a record show the path
// of a private file in place of a link, as a program reads it.
func ReadingPaths(ctx context.Context) context.Context {
	return context.WithValue(ctx, pathsKey{}, pathsOfPrivate)
}

// ReadingEveryPath returns a context on which the entries of a record show the
// path of a public file too, as a program that downloads it asks for it.
func ReadingEveryPath(ctx context.Context) context.Context {
	return context.WithValue(ctx, pathsKey{}, pathsOfAll)
}

// IsPath reports whether an entry on ctx shows the path of the files.
func (s Storage) IsPath(ctx context.Context) bool {
	shown, _ := ctx.Value(pathsKey{}).(paths)

	return shown == pathsOfAll || shown == pathsOfPrivate && !s.IsPublic()
}

// Use returns the disk, in the application on each method's context.
func (s Storage) Use(ctx context.Context) *storage.Disk {
	if s.Disk == "" {
		return storage.From(ctx)
	}

	return storage.Use(s.Disk)
}

// Delete deletes the files at paths, and returns those that are left, each as
// paths names it.
func (s Storage) Delete(ctx context.Context, paths []string) []storage.DeleteFailure {
	disk := s.Use(ctx)
	var left []storage.DeleteFailure
	keep := func(path string, err error) {
		left = append(left, storage.DeleteFailure{Path: path, Err: fmt.Errorf("halogen: the file %s couldn't be deleted: %w", path, err)})
	}
	err := disk.DeleteMany(ctx, paths)
	if failed, ok := errors.AsType[*storage.DeleteError](err); ok {
		given := make(map[string]string, len(paths))
		for _, name := range paths {
			given[path.Clean(name)] = name
		}
		for _, failure := range failed.Failures {
			keep(cmp.Or(given[failure.Path], failure.Path), failure.Err)
		}
	} else if err != nil {
		// The disk refuses every path when one is invalid.
		for _, path := range paths {
			if err := disk.Delete(ctx, path); err != nil {
				keep(path, err)
			}
		}
	}

	return left
}

// URL returns the URL of the file at path: its public URL, or for a private
// file, a signed URL that lasts at least 30 minutes.
func (s Storage) URL(ctx context.Context, path string) (string, error) {
	disk := s.Use(ctx)
	if s.IsPublic() {
		return disk.URL(ctx, path)
	}

	return disk.TemporaryURL(ctx, path, untilLinkEnd(ctx))
}

// DownloadURL returns a signed URL that lasts at least 30 minutes and downloads
// the file at path under name, or under its own name when name is empty.
func (s Storage) DownloadURL(ctx context.Context, path, name string) (string, error) {
	return s.Use(ctx).TemporaryURL(ctx, path, untilLinkEnd(ctx), storage.DownloadAs(name))
}

// Upload is what a file field uploads, and where its saves store the files.
type Upload struct {
	Storage Storage
	// Directory is the directory of the disk that the files go in, without
	// slashes at its ends.
	Directory string
	// Multiple is whether the field holds a list of files.
	Multiple bool
	Rules    Rules
	// Names is the column of the form's field that holds the names the files
	// had on the user's computer, or "".
	Names string
	// Downloadable is whether the field offers its files as downloads.
	Downloadable bool
	// Openable is whether the field opens its files over the page.
	Openable bool
	// FileName, when set, names a stored file after the name it had on the
	// user's computer, in a random directory of its own.
	FileName func(name string) string
	// KeptWithoutRecord is whether the files stay when their record is
	// deleted for good.
	KeptWithoutRecord bool
}

// Destination returns where a save stores the upload named name on the
// user's computer, which waits at temporary: in the field's directory, under
// a random name of its own with the upload's extension, or with FileName,
// under the name it gives in a random directory of its own. Each save that
// takes an upload stores its own copy, so that two saves of one token never
// share a file.
func (u Upload) Destination(name, temporary string) string {
	file := str.Random(storedNameLength)
	if u.FileName != nil {
		file += "/" + safeName(u.FileName(safeName(name)))
	} else if extension := path.Ext(temporary); len(extension) > 1 {
		file += extension
	}
	if u.Directory == "" {
		return file
	}

	return u.Directory + "/" + file
}

// StoredName returns the random part of path, when [Upload.Destination] gave
// it. Any other path, such as a default image's that the host put there, or
// one that reached the column past the field, names a file that isn't the
// field's.
func (u Upload) StoredName(path string) (string, bool) {
	file := path
	if u.Directory != "" {
		var ok bool
		if file, ok = strings.CutPrefix(path, u.Directory+"/"); !ok {
			return "", false
		}
	}
	end := strings.IndexFunc(file, func(char rune) bool {
		return (char < '0' || char > '9') && (char < 'A' || char > 'Z') && (char < 'a' || char > 'z')
	})
	if end < 0 {
		end = len(file)
	}
	name, rest := file[:end], file[end:]
	if len(name) != storedNameLength {
		return "", false
	}
	given, hasGiven := strings.CutPrefix(rest, "/")
	extension, hasExtension := strings.CutPrefix(rest, ".")

	return name, rest == "" || hasGiven && given != "" && safeName(given) == given || hasExtension && !strings.ContainsAny(extension, `/\`)
}

func safeName(name string) string {
	name = strings.TrimSpace(name[strings.LastIndexAny(name, `/\`)+1:])
	if name == "" || name == "." || name == ".." {
		return str.Random(40)
	}

	return name
}

// Rules are the checks of each upload of a file field, which the upload
// request validates the file with, and which a save checks again on the file
// that waits for it, in case they changed since.
type Rules struct {
	Image             bool
	AcceptedFileTypes []string
	// MinSize and MaxSize are in kilobytes of 1,024 bytes, or 0 for none.
	MinSize, MaxSize int64
	Dimensions       schema.ImageDimensions
	AspectRatio      *schema.AspectRatio
}

// Validation returns the rules that the upload request checks the file
// with.
func (r Rules) Validation() []validation.Rule {
	var rules []validation.Rule
	if r.Image {
		rules = append(rules, rule.Image)
	}
	if len(r.AcceptedFileTypes) > 0 {
		rules = append(rules, rule.Mimes(r.AcceptedFileTypes...))
	}
	if r.MinSize > 0 {
		rules = append(rules, rule.Min(r.MinSize))
	}
	if r.MaxSize > 0 {
		rules = append(rules, rule.Max(r.MaxSize))
	}
	if r.hasShape() {
		rules = append(rules, shapeRule{r})
	}

	return rules
}

func (r Rules) hasShape() bool {
	return r.AspectRatio != nil || r.Dimensions != (schema.ImageDimensions{})
}

// Problem returns why the upload that waits at path of disk no longer passes
// the rules, as a message that names the field attribute, or "".
func (r Rules) Problem(ctx context.Context, disk *storage.Disk, path, attribute string) (string, error) {
	size, err := disk.Size(ctx, path)
	if err != nil {
		return "", err
	}
	var failure *validation.Failure
	switch {
	case r.MinSize > 0 && size < r.MinSize*1024:
		failure = &validation.Failure{Message: messages.Message(ctx, "validation.min.file"), Replace: map[string]string{"min": fmt.Sprint(r.MinSize)}}
	case r.MaxSize > 0 && size > r.MaxSize*1024:
		failure = &validation.Failure{Message: messages.Message(ctx, "validation.max.file"), Replace: map[string]string{"max": fmt.Sprint(r.MaxSize)}}
	case r.hasShape():
		file, err := disk.ReadStream(ctx, path)
		if err != nil {
			return "", err
		}
		failure = r.shapeProblem(ctx, file)
		if err := file.Close(); err != nil {
			return "", err
		}
	}
	if failure == nil {
		return "", nil
	}
	message := messages.Attribute(failure.Message, attribute)
	for name, value := range failure.Replace {
		message = strings.ReplaceAll(message, ":"+name, value)
	}

	return message, nil
}

func (r Rules) shapeProblem(ctx context.Context, file io.Reader) *validation.Failure {
	config, _, err := image.DecodeConfig(file)
	if err != nil {
		return &validation.Failure{Rule: "image", Message: messages.Message(ctx, "validation.image")}
	}
	width, height := int64(config.Width), int64(config.Height)
	pixels := func(key string, bound int64) *validation.Failure {
		return &validation.Failure{Rule: "dimensions", Message: messages.Message(ctx, key), Replace: map[string]string{"pixels": fmt.Sprint(bound)}}
	}
	bounds := r.Dimensions
	switch {
	case bounds.MinWidth != nil && width < *bounds.MinWidth:
		return pixels("validation.dimensions.min_width", *bounds.MinWidth)
	case bounds.MaxWidth != nil && width > *bounds.MaxWidth:
		return pixels("validation.dimensions.max_width", *bounds.MaxWidth)
	case bounds.MinHeight != nil && height < *bounds.MinHeight:
		return pixels("validation.dimensions.min_height", *bounds.MinHeight)
	case bounds.MaxHeight != nil && height > *bounds.MaxHeight:
		return pixels("validation.dimensions.max_height", *bounds.MaxHeight)
	}
	ratio := r.AspectRatio
	if ratio == nil || ratio.Height == 0 {
		return nil
	}
	// Laravel's dimensions rule allows an image a pixel of rounding.
	wanted := float64(ratio.Width) / float64(ratio.Height)
	tolerance := 1 / (float64(min(width, height)) + 1)
	if math.Abs(wanted-float64(width)/float64(max(height, 1))) > tolerance {
		return &validation.Failure{
			Rule:    "dimensions",
			Message: messages.Message(ctx, "validation.dimensions.ratio"),
			Replace: map[string]string{"ratio": fmt.Sprintf("%d:%d", ratio.Width, ratio.Height)},
		}
	}

	return nil
}

type shapeRule struct {
	rules Rules
}

// Validate checks the field's file, when it holds one.
func (s shapeRule) Validate(ctx context.Context, field validation.Field) error {
	file, ok := field.File()
	if !ok {
		return nil
	}
	reader, err := file.Open()
	if err != nil {
		return err
	}
	failure := s.rules.shapeProblem(ctx, reader)
	if err := reader.Close(); err != nil {
		return err
	}
	if failure != nil {
		return failure
	}

	return nil
}

// Target is the form whose save, or the modal whose run, takes an upload's
// token. A token binds to its target and to its field's path within it, so
// that a token uploaded for a lenient field, or for an action's modal, never
// fills another field.
type Target string

// ResourceTarget is a resource's create or edit form.
func ResourceTarget(slug string) Target {
	return Target("resource:" + slug)
}

// ResourceActionTarget is the modal of one of a resource's actions.
func ResourceActionTarget(slug, action string) Target {
	return Target("resource:" + slug + ":action:" + action)
}

// PageTarget is a schema page's form.
func PageTarget(slug string) Target {
	return Target("page:" + slug)
}

// PageActionTarget is the modal of one of a schema page's header actions.
func PageActionTarget(slug, action string) Target {
	return Target("page:" + slug + ":action:" + action)
}

// Binding returns what a token for the field at path binds to. A field
// within a repeater's items or a builder's blocks is named by the path of
// its field without the items' indexes, as speakers.headshot.
func (t Target) Binding(path string) string {
	return string(t) + ":field:" + path
}

// Token is what an upload's token holds, encrypted with the application's
// key: the files disk and the path where the upload waits, what it binds to,
// the name it had on the user's computer, the session whose saves take it,
// by its CSRF token, or the record whose collaborative document holds it,
// by its primary key, whose editors' saves take it, and until when, in Unix
// seconds.
type Token struct {
	Disk     string `json:"disk"`
	Path     string `json:"path"`
	Binding  string `json:"binding"`
	Name     string `json:"name"`
	Session  string `json:"session"`
	Document string `json:"document,omitzero"`
	Expires  int64  `json:"expires"`
}

// Owner returns the directory of TemporaryDirectory that holds the uploads
// of the user whose auth identifier is id.
func Owner(id string) string {
	return hex.EncodeToString([]byte(id))
}

// Keep keeps upload, which the user owner uploaded for binding in the session
// whose CSRF token is session, or for the collaborative document of the
// record whose primary key is document, in that user's directory of the
// files disk until a save stores it, and returns the token that the form
// submits in its place.
func Keep(ctx context.Context, files Storage, owner, binding, session, document string, upload *web.Upload) (string, error) {
	waiting, err := upload.Store(ctx, files.Use(ctx), TemporaryDirectory+"/"+owner)
	if err != nil {
		return "", err
	}

	return crypt.Encrypt(ctx, Token{
		Disk:     files.Disk,
		Path:     waiting,
		Binding:  binding,
		Name:     upload.Name,
		Session:  session,
		Document: document,
		Expires:  date.Now(ctx).Add(UploadLifetime).Unix(),
	})
}

// Read returns the token that value is, or false when it is none, such as a
// stored path.
func Read(ctx context.Context, value string) (Token, bool) {
	token, err := crypt.Decrypt[Token](ctx, value)

	return token, err == nil && token.Path != ""
}

// PendingBytes returns the bytes of the uploads of the user owner on the
// files disk that no save has taken yet, and that are still within their
// day.
func PendingBytes(ctx context.Context, files Storage, owner string) (int64, error) {
	disk := files.Use(ctx)
	cutoff := date.Now(ctx).Add(-UploadLifetime)
	var total int64
	for path, err := range disk.Files(ctx, TemporaryDirectory+"/"+owner) {
		if err != nil {
			return 0, err
		}
		file, err := disk.Stat(ctx, path)
		if err != nil {
			return 0, err
		}
		if !file.LastModified.Before(cutoff) {
			total += file.Size
		}
	}

	return total, nil
}

// Prune deletes the uploads on the files disk that no save took within
// their day, and returns how many it deleted.
func Prune(ctx context.Context, files Storage) (int, error) {
	return PruneOlder(ctx, files, TemporaryDirectory, UploadLifetime)
}

// PruneOlder deletes the files in directory of the files disk, at any
// depth, last written more than lifetime ago, and returns how many it
// deleted. A file that went since the listing, as a finished import's do, is
// passed over, and one that can't be deleted leaves the others to go.
func PruneOlder(ctx context.Context, files Storage, directory string, lifetime time.Duration) (int, error) {
	disk := files.Use(ctx)
	cutoff := date.Now(ctx).Add(-lifetime)
	var stale []string
	for path, err := range disk.AllFiles(ctx, directory) {
		if err != nil {
			return 0, err
		}
		modified, err := disk.LastModified(ctx, path)
		if errors.Is(err, fs.ErrNotExist) {
			continue
		}
		if err != nil {
			return 0, err
		}
		if modified.Before(cutoff) {
			stale = append(stale, path)
		}
	}
	left := files.Delete(ctx, stale)
	failed := make([]error, len(left))
	for i, failure := range left {
		failed[i] = failure.Err
	}

	return len(stale) - len(left), errors.Join(failed...)
}
