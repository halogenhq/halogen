package bind_test

import (
	"encoding/json/jsontext"
	"net/url"
	"testing"

	"go.laravel.com/pagination"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

func parcels(codes ...string) []schema.ResourceRecord {
	rows := make([]schema.ResourceRecord, len(codes))
	for i, code := range codes {
		rows[i] = schema.ResourceRecord{"code": jsontext.Value(`"` + code + `"`)}
	}

	return rows
}

func TestASimplePageLinksItsNeighboursWithTheListsSearchSortAndFilters(t *testing.T) {
	link, err := url.Parse("http://localhost/admin/parcels?search=express&sort=-delay&filter%5Bdelivered%5D=1&page=2")
	if err != nil {
		t.Fatal(err)
	}
	page := pagination.Page{Number: 2, Size: 2, URL: link}
	records, data, err := bind.PageRecords(pagination.NewSimple(parcels("C", "D", "E"), page).WithQueryString())
	if err != nil {
		t.Fatal(err)
	}
	simple := records.Simple
	if simple == nil || records.Paginator != nil || records.Cursor != nil {
		t.Fatalf("a simple paginator reads as %+v", records)
	}
	const base = "http://localhost/admin/parcels?search=express&sort=-delay&filter%5Bdelivered%5D=1&page="
	if simple.NextPageURL == nil || *simple.NextPageURL != base+"3" {
		t.Errorf("the next page is %v, not %s3", simple.NextPageURL, base)
	}
	if simple.PrevPageURL == nil || *simple.PrevPageURL != base+"1" {
		t.Errorf("the previous page is %v, not %s1", simple.PrevPageURL, base)
	}
	if len(data) != 2 || string(data[1]["code"]) != `"D"` || simple.CurrentPage != 2 || *simple.From != 3 || *simple.To != 4 {
		t.Errorf("the page holds %v, page %d from %v to %v", data, simple.CurrentPage, simple.From, simple.To)
	}
}

func TestASimplePageWithoutTheRowPastItHasNoNextPage(t *testing.T) {
	records, _, err := bind.PageRecords(pagination.NewSimple(parcels("A", "B"), pagination.Page{Number: 1, Size: 2}))
	if err != nil {
		t.Fatal(err)
	}
	if records.Simple.NextPageURL != nil || records.Simple.PrevPageURL != nil {
		t.Errorf("a first page of every row links %v and %v", records.Simple.NextPageURL, records.Simple.PrevPageURL)
	}
}

func TestACountedPageReadsAsANumberedPaginator(t *testing.T) {
	records, data, err := bind.PageRecords(pagination.New(parcels("A", "B"), 5, pagination.Page{Number: 1, Size: 2}))
	if err != nil {
		t.Fatal(err)
	}
	if records.Paginator == nil || records.Paginator.Total != 5 || records.Paginator.LastPage != 3 || len(data) != 2 {
		t.Errorf("a counted page reads as %+v", records)
	}
}
