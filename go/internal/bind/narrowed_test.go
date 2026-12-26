package bind

import (
	"context"
	"reflect"
	"strings"
	"testing"

	"go.laravel.com/model"
)

type draft struct {
	ID     int64  `json:"id"`
	Status string `json:"status"`
}

type reviewer struct {
	ID int64 `json:"id"`
}

func scopedDrafts(query *model.Builder[draft]) *model.Builder[draft] {
	return query.WhereEq("status", "draft")
}

func reviewed(_ context.Context, query *model.Builder[draft], _ *reviewer) (*model.Builder[draft], error) {
	return query, nil
}

func TestADeclarationSaysWhichModelAndUserItsFunctionsTake(t *testing.T) {
	var none Narrowed
	if none.IsSet() || none.Callbacks() != nil || none.User() != nil || ScopeOf[draft](nil) != nil || QueryOf[draft, reviewer](nil) != nil {
		t.Error("a declaration without a function narrows its query")
	}
	drafts, reviewers := reflect.TypeFor[draft](), reflect.TypeFor[reviewer]()
	both := Narrowed{Scope: ScopeOf(scopedDrafts), Query: QueryOf(reviewed)}
	if !both.IsSet() || both.User() != reviewers || !reflect.DeepEqual(both.Callbacks(), []Callback{{Model: drafts}, {Model: drafts, User: reviewers}}) {
		t.Errorf("the functions take %+v", both.Callbacks())
	}
	if err := both.CheckRelated("the select", "the relationship's", drafts); err != nil {
		t.Error(err)
	}
	if err := both.CheckRelated("the select", "the relationship's", reviewers); err == nil || err.Error() != "the select's Scope narrows a query of bind.draft, but the relationship's records are bind.reviewer" {
		t.Errorf("a scope of another model checks with %v", err)
	}
	for _, callback := range both.Callbacks() {
		if err := callback.Check("the mine filter", drafts, reviewers); err != nil {
			t.Error(err)
		}
		if err := callback.Check("the mine filter", reviewers, reviewers); err == nil || !strings.Contains(err.Error(), "write it over *model.Builder[reviewer]") {
			t.Errorf("a function over another model checks with %v", err)
		}
	}
	if err := both.Callbacks()[1].Check("the mine filter", drafts, drafts); err == nil || !strings.Contains(err.Error(), "for the user type *reviewer") {
		t.Errorf("a function for another user checks with %v", err)
	}
}
