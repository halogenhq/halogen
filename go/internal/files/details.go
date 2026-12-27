package files

import (
	"bytes"
	"context"
	"errors"
	"fmt"
	"io"
	"io/fs"
	"net/http"
	"net/url"
	"path"
	"slices"
	"strings"

	laravel "go.laravel.com"
	"go.laravel.com/crypt"
	"go.laravel.com/date"
	"go.laravel.com/storage"
	"go.laravel.com/web"
	"golang.org/x/sync/errgroup"

	"halogenhq.dev/halogen/schema"
)

// PDFPath is where a panel serves the PDFs that it shows over a page, under
// the panel's own path.
const PDFPath = "/uploads/pdf"

// The longest signature lies within them: the document type of a WebM file's
// header.
const headLength = 64

const concurrentReads = 8

const pdfType = "application/pdf"

const pdfPurpose = "halogen.pdf"

var mp4Brands = []string{"isom", "iso2", "iso3", "iso4", "iso5", "iso6", "mp41", "mp42", "avc1", "dash", "M4V ", "MSNV"}

// viewedAs returns the type and the viewer of a file that starts with head,
// or "" for one that the panel only downloads. The name, the extension and
// the type that a disk reports are the uploader's to choose, so none of them
// counts, and HTML, SVG and XML are only ever downloads.
// conformance/vectors/file-types.json holds the cases that every language
// answers alike.
func viewedAs(head []byte) (string, schema.FileViewer) {
	head = head[:min(len(head), headLength)]
	starts := func(signature string) bool { return bytes.HasPrefix(head, []byte(signature)) }
	holds := func(word string) bool { return bytes.Contains(head, []byte(word)) }
	kind := ""
	if len(head) >= 12 {
		kind = string(head[8:12])
	}
	switch {
	case starts("\x89PNG\r\n\x1a\n"):
		return "image/png", schema.FileViewerImage
	case starts("\xff\xd8\xff"):
		return "image/jpeg", schema.FileViewerImage
	case starts("GIF87a"), starts("GIF89a"):
		return "image/gif", schema.FileViewerImage
	case starts("%PDF-"):
		return pdfType, schema.FileViewerPDF
	case starts("RIFF") && kind == "WEBP":
		return "image/webp", schema.FileViewerImage
	case starts("RIFF") && kind == "WAVE":
		return "audio/wav", schema.FileViewerAudio
	case starts("\x1a\x45\xdf\xa3") && holds("\x42\x82\x84webm"):
		return "video/webm", schema.FileViewerVideo
	case starts("OggS") && (holds("OpusHead") || holds("\x01vorbis")):
		return "audio/ogg", schema.FileViewerAudio
	case starts("fLaC"):
		return "audio/flac", schema.FileViewerAudio
	case starts("ID3"), isMP3Frame(head):
		return "audio/mpeg", schema.FileViewerAudio
	case len(head) >= 12 && string(head[4:8]) == "ftyp":
		switch {
		case kind == "avif", kind == "avis":
			return "image/avif", schema.FileViewerImage
		case kind == "M4A ", kind == "M4B ":
			return "audio/mp4", schema.FileViewerAudio
		case kind == "qt  ":
			return "video/quicktime", schema.FileViewerVideo
		case slices.Contains(mp4Brands, kind):
			return "video/mp4", schema.FileViewerVideo
		}
	}

	return "", ""
}

// A frame of layer III with a version, a bitrate and a sample rate that
// exist.
func isMP3Frame(head []byte) bool {
	if len(head) < 3 || head[0] != 0xff {
		return false
	}
	version, rates := head[1], head[2]

	return version&0xe6 == 0xe2 && version&0x18 != 0x08 && rates>>4 != 0 && rates>>4 != 15 && rates&0x0c != 0x0c
}

func readHead(file io.Reader) ([]byte, error) {
	head := make([]byte, headLength)
	read, err := io.ReadFull(file, head)
	if err != nil && !errors.Is(err, io.EOF) && !errors.Is(err, io.ErrUnexpectedEOF) {
		return nil, err
	}

	return head[:read], nil
}

func isMissing(err error) bool {
	return errors.Is(err, fs.ErrNotExist) || errors.Is(err, fs.ErrInvalid)
}

// Details returns what the browser may know of the file at stored, which its
// record keeps the name name of. The caller checks that the user may see it.
// A file that the disk lacks has its name alone, and one that the disk can't
// read only downloads.
func (s Storage) Details(ctx context.Context, stored, name string) (schema.FileDetails, error) {
	if strings.TrimSpace(name) == "" {
		name = path.Base(stored)
	}
	details := schema.FileDetails{Name: name}
	size, kind, viewer, err := s.view(ctx, stored)
	if isMissing(err) {
		return details, nil
	}
	if err != nil {
		laravel.Report(ctx, err)
	} else {
		details.Size = &size
	}
	expires := date.Now(ctx).Add(linkLifetime).Unix()
	disk := s.Use(ctx)
	download, err := s.DownloadURL(ctx, stored, name)
	if err != nil {
		return details, err
	}
	details.DownloadURL, details.ExpiresAt = &download, &expires
	var shown string
	switch viewer {
	case "":
		return details, nil
	case schema.FileViewerPDF:
		shown, err = s.pdfURL(ctx, stored, name, expires)
	default:
		shown, err = disk.TemporaryURL(ctx, stored, linkLifetime, storage.InlineAs(name), storage.ContentType(kind))
	}
	if err != nil {
		return details, err
	}
	if shown != "" {
		details.Type, details.Viewer, details.URL = &kind, viewer, &shown
	}

	return details, nil
}

func (s Storage) view(ctx context.Context, stored string) (size int64, kind string, viewer schema.FileViewer, err error) {
	file, err := s.Use(ctx).ReadStream(ctx, stored)
	if err != nil {
		return 0, "", "", err
	}
	head, err := readHead(file)
	if err = errors.Join(err, file.Close()); err != nil {
		return 0, "", "", err
	}
	kind, viewer = viewedAs(head)

	return file.Size, kind, viewer, nil
}

// Named is a stored file with the name that its record keeps of it, or "".
type Named struct {
	Path, Name string
}

// AllDetails returns the [Storage.Details] of each of files, in order, a few
// at a time.
func (s Storage) AllDetails(ctx context.Context, files []Named) ([]schema.FileDetails, error) {
	details := make([]schema.FileDetails, len(files))
	reads, ctx := errgroup.WithContext(ctx)
	reads.SetLimit(concurrentReads)
	for i, file := range files {
		reads.Go(func() error {
			var err error
			details[i], err = s.Details(ctx, file.Path, file.Name)
			return err
		})
	}

	return details, reads.Wait()
}

// OpenableImages returns the images at paths as an entry or a column that
// opens them shows them: the [schema.FileDetails] of each file whose bytes
// are an image's, and the URL alone of any other. With checks, it leaves out
// the files that the disk lacks.
func (s Storage) OpenableImages(ctx context.Context, paths []string, checks bool) ([]any, error) {
	named := make([]Named, len(paths))
	for i, stored := range paths {
		named[i].Path = stored
	}
	details, err := s.AllDetails(ctx, named)
	if err != nil {
		return nil, err
	}
	images := make([]any, 0, len(paths))
	for i, file := range details {
		if file.Viewer == schema.FileViewerImage {
			images = append(images, file)
			continue
		}
		if checks && file.DownloadURL == nil {
			continue
		}
		shown, err := s.URL(ctx, paths[i])
		if err != nil {
			return nil, err
		}
		images = append(images, shown)
	}

	return images, nil
}

type pdfsKey struct{}

// WithPDFs returns a context whose panel, at the path panel, serves the PDFs
// of [Storage.Details].
func WithPDFs(ctx context.Context, panel string) context.Context {
	return context.WithValue(ctx, pdfsKey{}, panel+PDFPath)
}

// A pdfToken names the file of a PDF's URL, as a disk's signature does in
// the framework's. Purpose keeps any other value that the application
// encrypts from standing for one.
type pdfToken struct {
	Purpose string `json:"purpose"`
	Disk    string `json:"disk"`
	Path    string `json:"path"`
	Name    string `json:"name"`
	Expires int64  `json:"expires"`
}

// A disk serves its files in a sandbox, in which WebKit draws no PDF, and
// from a bucket's origin, which the panel's policy frames nothing of, so the
// panel serves the PDFs itself. It is "" outside a panel.
func (s Storage) pdfURL(ctx context.Context, stored, name string, expires int64) (string, error) {
	served, ok := ctx.Value(pdfsKey{}).(string)
	if !ok {
		return "", nil
	}
	token, err := crypt.Encrypt(ctx, pdfToken{Purpose: pdfPurpose, Disk: s.Disk, Path: stored, Name: name, Expires: expires})
	if err != nil {
		return "", err
	}

	return served + "?file=" + url.QueryEscape(token), nil
}

// ShowPDF serves the PDF that the URL's token names. The token is the
// authorization, as a signed URL's signature is, so the route has no
// session. Every refusal is the same 404. The file is read again, since
// another may have taken its path since the page showed.
func ShowPDF(r *web.Request) *web.Response {
	token, err := crypt.Decrypt[pdfToken](r, r.URL.Query().Get("file"))
	if err != nil || token.Purpose != pdfPurpose || token.Expires <= date.Now(r).Unix() {
		return web.Abort(http.StatusNotFound)
	}
	file, err := Storage{Disk: token.Disk}.Use(r).ReadStream(r, token.Path)
	if isMissing(err) {
		return web.Abort(http.StatusNotFound)
	}
	if err != nil {
		return web.Fail(err)
	}
	head, err := readHead(file)
	if err != nil {
		return web.Fail(errors.Join(err, file.Close()))
	}
	if _, viewer := viewedAs(head); viewer != schema.FileViewerPDF {
		if err := file.Close(); err != nil {
			return web.Fail(err)
		}
		return web.Abort(http.StatusNotFound)
	}

	return web.Stream(func(w io.Writer) error {
		_, err := io.Copy(w, io.MultiReader(bytes.NewReader(head), file))
		return errors.Join(err, file.Close())
	}).
		WithHeader("Content-Type", pdfType).
		WithHeader("Content-Length", fmt.Sprint(file.Size)).
		WithHeader("Content-Disposition", "inline; filename*=UTF-8''"+strings.ReplaceAll(url.QueryEscape(token.Name), "+", "%20")).
		WithHeader("X-Content-Type-Options", "nosniff").
		// Without sandbox, in which WebKit draws no PDF.
		WithHeader("Content-Security-Policy", "default-src 'none'; base-uri 'none'; form-action 'none'").
		WithHeader("Referrer-Policy", "no-referrer").
		WithHeader("Cache-Control", "private, no-store")
}

// NamedImages returns the images of items, in their order.
func NamedImages[I schema.Pictured](items []I) []schema.NamedImage {
	images := make([]schema.NamedImage, len(items))
	for at, item := range items {
		images[at] = item.NamedImage()
	}

	return images
}
