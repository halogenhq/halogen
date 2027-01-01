package barcodes

import (
	"context"
	"fmt"
	"slices"
	"strings"

	"go.laravel.com/auth"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
)

// mostFound is how many records of one field a scan answers at most.
const mostFound = 20

// longestCode is the most that a QR code holds.
const longestCode = 2331

// lookup is a field that holds the codes of a resource's records.
type lookup struct {
	slug string
	find func(ctx context.Context, codes []string) ([]halogen.RecordLink, error)
}

func finder[M any, U auth.Authenticatable, V Text](resource *halogen.Resource[M, U], column string, field func(record *M) *V) func(context.Context, []string) ([]halogen.RecordLink, error) {
	return func(ctx context.Context, codes []string) ([]halogen.RecordLink, error) {
		query, err := resource.ScopedQuery(ctx)
		if err != nil {
			return nil, err
		}
		records, err := query.WhereIn(column, codes).Limit(mostFound).Get(ctx)
		if err != nil {
			return nil, err
		}
		// A database may take a code for one in another case, which this tells apart.
		records = slices.DeleteFunc(records, func(record M) bool { return !slices.Contains(codes, textOf(*field(&record))) })
		if len(records) == 0 {
			return nil, nil
		}
		keys := make([]string, len(records))
		for at, key := range model.Keys(records) {
			keys[at] = fmt.Sprint(key)
		}
		links, err := halogen.RecordLinks(ctx, model.MorphName[M](), keys)
		if err != nil {
			return nil, err
		}
		var found []halogen.RecordLink
		for _, key := range keys {
			if link, ok := links[key]; ok && link.URL != "" {
				found = append(found, link)
			}
		}

		return found, nil
	}
}

// findByCode answers the records that have a code and a page that the user
// may open.
type findByCode[U auth.Authenticatable] struct{ lookups []lookup }

type scanned struct {
	Code string `json:"code"`
}

type scanAnswer struct {
	Records []foundRecord `json:"records"`
}

type foundRecord struct {
	Title string `json:"title"`
	Label string `json:"label"`
	URL   string `json:"url"`
}

func (findByCode[U]) Name() string { return "scan" }

func (f findByCode[U]) Handle(ctx context.Context, _ *U, input scanned) (scanAnswer, error) {
	answer := scanAnswer{Records: []foundRecord{}}
	codes := twins(strings.TrimSpace(input.Code))
	if codes == nil {
		return answer, nil
	}
	for _, lookup := range f.lookups {
		links, err := lookup.find(ctx, codes)
		if err != nil {
			return scanAnswer{}, err
		}
		for _, link := range links {
			record := foundRecord{Title: link.Title, Label: link.ModelLabel, URL: link.URL}
			if !slices.Contains(answer.Records, record) {
				answer.Records = append(answer.Records, record)
			}
		}
	}

	return answer, nil
}

// twins returns the code and the other way to write it: a UPC-A is the EAN-13
// that starts with 0, and scanners send either.
func twins(code string) []string {
	switch {
	case code == "" || len(code) > longestCode:
		return nil
	case len(code) == 13 && code[0] == '0' && holdsOnly(code, "0123456789"):
		return []string{code, code[1:]}
	case len(code) == 12 && holdsOnly(code, "0123456789"):
		return []string{code, "0" + code}
	default:
		return []string{code}
	}
}
