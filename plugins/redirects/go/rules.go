package redirects

import (
	"context"
	"slices"
	"strings"

	"go.laravel.com/lang"
	"go.laravel.com/model"
	"go.laravel.com/validation"
	"go.laravel.com/web"
)

// How many redirects in a row are followed before they count as a circle.
const longestChain = 10

// Where the redirects lead a path that the website has no page at.
type lead struct {
	// Zero for a redirect that a form is about to write.
	redirect int64
	// Empty when the path has no redirect.
	address string
	status  Status
	// Back to the path itself, or to an address that the plugin doesn't
	// allow.
	broken bool
}

// Where path leads, by its nearest redirect, once the redirects that follow
// it lead somewhere.
func (s *settings) lead(ctx context.Context, path string) (lead, error) {
	return s.follow(ctx, path, nil)
}

func (s *settings) follow(ctx context.Context, path string, proposed *Redirect) (lead, error) {
	passed := map[string]bool{}
	var first lead
	for range longestChain {
		redirect, ok, err := nearest(ctx, path, proposed)
		if err != nil || !ok {
			return first, err
		}
		address := filled(redirect.FromPath, redirect.ToPath, path)
		if !isAllowed(address, s.externalOrigins) {
			if first.address == "" {
				first.broken = true
			}
			return first, nil
		}
		next := PathOf(address)
		// A section may lead to a page inside itself, whose own redirect
		// changes nothing.
		if first.address != "" && next == path {
			return first, nil
		}
		if first.address == "" {
			first = lead{redirect: redirect.ID, address: address, status: redirect.Status}
		}
		if !strings.HasPrefix(address, "/") {
			return first, nil
		}
		passed[path] = true
		if path = next; passed[path] {
			return lead{broken: true}, nil
		}
	}

	return lead{broken: true}, nil
}

// The nearest redirect of path, with proposed in place of the row that it
// changes.
func nearest(ctx context.Context, path string, proposed *Redirect) (redirect Redirect, ok bool, err error) {
	addresses := addressesFor(path)
	redirects, err := model.Query[Redirect]().WhereIn("from_path", addresses).Get(ctx)
	if err != nil {
		return Redirect{}, false, err
	}
	if proposed != nil {
		redirects = slices.DeleteFunc(redirects, func(r Redirect) bool { return r.ID == proposed.ID || r.FromPath == proposed.FromPath })
		redirects = append(redirects, *proposed)
	}
	for _, address := range addresses {
		if i := slices.IndexFunc(redirects, func(r Redirect) bool { return r.FromPath == address }); i >= 0 {
			return redirects[i], true, nil
		}
	}

	return Redirect{}, false, nil
}

// Refuses a redirect that the website couldn't answer with, each problem
// under the field that has it. id is zero for a redirect to add.
func (s *settings) check(ctx context.Context, id int64, from, to string) error {
	var problems validation.Errors
	if !hasValidWildcard(from) {
		problems = append(problems, problem("from_path", lang.Get(ctx, "A * stands at the end alone, after a slash, as in /blog/*.")))
	}
	_, fromSection := sectionOf(from)
	switch {
	case !isAllowed(to, s.externalOrigins) && len(s.externalOrigins) == 0:
		problems = append(problems, problem("to_path", lang.Get(ctx, "Enter a path of the website, such as /about.")))
	case !isAllowed(to, s.externalOrigins):
		problems = append(problems, problem("to_path", lang.Get(ctx, "Enter a path of the website, such as /about, or an address of :websites.",
			"websites", strings.Join(s.externalOrigins, ", "))))
	case strings.Contains(to, "*") && (!fromSection || !hasValidWildcard(to)):
		problems = append(problems, problem("to_path", lang.Get(ctx, "A * stands at the end alone, and only where the old address ends in one too.")))
	}
	if len(problems) > 0 {
		return &web.InputError{Fields: problems}
	}
	leads, err := s.follow(ctx, from, &Redirect{ID: id, FromPath: from, ToPath: to, Status: StatusPermanent})
	if err != nil {
		return err
	}
	if leads.broken {
		return refused("to_path", lang.Get(ctx, "This address leads back to the old one."))
	}

	return nil
}

func problem(field, message string) validation.FieldError {
	return validation.FieldError{Field: field, Messages: []string{message}}
}

func refused(field, message string) error {
	return &web.InputError{Fields: validation.Errors{problem(field, message)}}
}
