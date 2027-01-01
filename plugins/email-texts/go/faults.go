package emailtexts

import (
	"context"
	"slices"
	"strings"

	"go.laravel.com/lang"

	"halogenhq.dev/halogen/richcontent"
)

// faults is why a text isn't sent: the tags that it names and the email hasn't,
// and those that the email needs and it lacks.
type faults struct{ unknownInSubject, unknownInBody, missing []string }

func (f faults) isEmpty() bool { return len(f.unknown())+len(f.missing) == 0 }

func (f faults) unknown() []string {
	unknown := slices.Clone(f.unknownInSubject)
	for _, name := range f.unknownInBody {
		if !slices.Contains(unknown, name) {
			unknown = append(unknown, name)
		}
	}

	return unknown
}

// reason is for the log.
func (f faults) reason() string {
	var parts []string
	if unknown := f.unknown(); len(unknown) > 0 {
		parts = append(parts, "the email has no "+listed(unknown))
	}
	if len(f.missing) > 0 {
		parts = append(parts, "the email needs "+listed(f.missing))
	}

	return strings.Join(parts, ", and ")
}

// notice is for the reader, in their language, or "" for none.
func (f faults) notice(ctx context.Context) string {
	unknown := f.unknown()
	switch {
	case len(unknown) > 0:
		return lang.Get(ctx, "This text isn't sent, because the email has no :tags any more. The default goes out.", "tags", listed(unknown))
	case len(f.missing) > 0:
		return lang.Get(ctx, "This text isn't sent, because the email needs :tags. The default goes out.", "tags", listed(f.missing))
	}

	return ""
}

func listed(tags []string) string {
	shown := make([]string, len(tags))
	for i, tag := range tags {
		shown[i] = "{{ " + tag + " }}"
	}

	return strings.Join(shown, ", ")
}

func (d *declaration) faults(ctx context.Context, text wording) (faults, error) {
	// Both readings fill each tag with nothing and keep its name.
	var inSubject, inBody []string
	richcontent.FillMergeTags(text.subject, noting(&inSubject))
	if _, err := richcontent.NewRenderer().MergeTagsFunc(noting(&inBody)).HTML(ctx, text.body); err != nil {
		return faults{}, err
	}
	var found faults
	for _, name := range inSubject {
		if (!d.has(name) || d.isHTML(name)) && !slices.Contains(found.unknownInSubject, name) {
			found.unknownInSubject = append(found.unknownInSubject, name)
		}
	}
	for _, name := range inBody {
		if !d.has(name) && !slices.Contains(found.unknownInBody, name) {
			found.unknownInBody = append(found.unknownInBody, name)
		}
	}
	for _, name := range d.required {
		if !slices.Contains(inSubject, name) && !slices.Contains(inBody, name) {
			found.missing = append(found.missing, name)
		}
	}

	return found, nil
}

func noting(names *[]string) func(name string) (string, bool) {
	return func(name string) (string, bool) {
		*names = append(*names, name)

		return "", true
	}
}
