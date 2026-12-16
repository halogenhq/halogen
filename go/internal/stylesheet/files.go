package stylesheet

import (
	"fmt"
	"io/fs"
	"path"
	"strings"
	"unicode/utf8"
)

// The constants of the root package that name the directives, for a problem's fix.
var constants = map[string]string{"style-src": "DirectiveStyleSrc", "font-src": "DirectiveFontSrc", "img-src": "DirectiveImgSrc"}

// Read returns the stylesheet at name of files and those that it imports,
// each after the ones that it imports itself, and a problem for each URL
// that they load and a panel can't serve: a file that files lacks or that
// lies outside them, one of the application's public directory, and one of
// another origin or inlined that the panel's Content Security Policy
// doesn't allow, as allows answers by directive.
func Read(files fs.FS, name string, allows func(directive, url string) bool) ([]*Sheet, []string) {
	r := &themeReader{files: files, allows: allows, seen: map[string]bool{}}
	r.read(name)

	return r.sheets, r.problems
}

type themeReader struct {
	files    fs.FS
	allows   func(directive, url string) bool
	seen     map[string]bool
	sheets   []*Sheet
	problems []string
}

func (r *themeReader) problem(format string, values ...any) {
	r.problems = append(r.problems, fmt.Sprintf(format, values...))
}

func (r *themeReader) read(name string) {
	if r.seen[name] {
		return
	}
	r.seen[name] = true
	content, err := fs.ReadFile(r.files, name)
	if err != nil {
		r.problem("%s can't be read: %s", name, err)

		return
	}
	if !utf8.Valid(content) {
		r.problem("%s isn't UTF-8", name)

		return
	}
	sheet := Parse(name, string(content))
	for _, load := range sheet.Loads {
		switch url := load.URL; locate(url) {
		case nowhere:
		case inline:
			if load.Directive != "img-src" && !r.allows(load.Directive, url) {
				r.problem("%s inlines a data: URL that the panel's Content Security Policy doesn't allow for %s: embed the file and load it by a path relative to %s", name, load.Directive, name)
			}
		case origin:
			if !r.allows(load.Directive, url) {
				r.problem("%s loads %s from an origin that the panel's Content Security Policy doesn't allow for %s: embed the file in the theme, or allow the origin with the panel's ContentSecurityPolicy(halogen.%s, ...)", name, url, load.Directive, constants[load.Directive])
			}
		case public:
			r.problem("%s loads %s from the application's public directory, which a theme can't rely on: embed the file and load it by a path relative to %s", name, url, name)
		case relative:
			r.load(name, load)
		}
	}
	r.sheets = append(r.sheets, sheet)
}

func (r *themeReader) load(from string, load Load) {
	file, ok := resolve(from, load.URL)
	if !ok {
		r.problem("%s loads %s, which is outside the theme's files", from, load.URL)

		return
	}
	if info, err := fs.Stat(r.files, file); err != nil || info.IsDir() {
		r.problem("%s loads %s, but the theme's files have no %s: embed it", from, load.URL, file)

		return
	}
	if load.Directive == "style-src" {
		r.read(file)
	}
}

type location int

const (
	nowhere location = iota
	inline
	origin
	public
	relative
)

func locate(url string) location {
	url = strings.TrimSpace(url)
	scheme, _, hasScheme := strings.Cut(url, ":")
	switch {
	case url == "" || url[0] == '#':
		return nowhere
	case hasScheme && strings.EqualFold(scheme, "data"):
		return inline
	case strings.HasPrefix(url, "//") || hasScheme && scheme != "" && !strings.ContainsAny(scheme, "/?#"):
		return origin
	case url[0] == '/':
		return public
	default:
		return relative
	}
}

func resolve(from, url string) (string, bool) {
	if at := strings.IndexAny(url, "?#"); at >= 0 {
		url = url[:at]
	}
	file := path.Join(path.Dir(from), strings.TrimSpace(url))

	return file, fs.ValidPath(file)
}
