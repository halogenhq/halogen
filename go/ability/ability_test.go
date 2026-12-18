package ability_test

import (
	"context"
	"testing"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/ability"
)

type member struct{ admin bool }

type post struct{ author *member }

var (
	viewFee = ability.New("PostPolicy", "view_fee", func(_ context.Context, user *member) error {
		return auth.Allow(user.admin)
	})
	update = ability.NewRecord("PostPolicy", "update", func(_ context.Context, user *member, p *post) error {
		return auth.Allow(p.author == user)
	})
)

func TestAnAbilityDeclaresItsNameAndDecidesAsItsCheck(t *testing.T) {
	if declared := viewFee.Declaration(); declared.Name != "PostPolicy::view_fee" || declared.Problem != nil || declared != viewFee.Declaration() {
		t.Errorf("viewFee declares %+v", declared)
	}
	if declared := update.Declaration(); declared.Name != "PostPolicy::update" || declared.Problem != nil {
		t.Errorf("update declares %+v", declared)
	}
	admin, writer := &member{admin: true}, &member{}
	if allowed, err := auth.Allows(t.Context(), admin, viewFee()); !allowed || err != nil {
		t.Errorf("an admin may not view the fee: %v", err)
	}
	if allowed, _ := auth.Allows(t.Context(), writer, viewFee()); allowed {
		t.Error("a writer may view the fee")
	}
	if allowed, _ := auth.Allows(t.Context(), writer, update(&post{author: writer})); !allowed {
		t.Error("a writer may not update their post")
	}
}

func TestAMalformedNameNamesNothing(t *testing.T) {
	declared := ability.New("PostPolicy", "viewFee", func(context.Context, *member) error { return nil }).Declaration()
	if declared.Name != "" || declared.Problem == nil || declared.Problem.Error() != "the method isn't in snake case" {
		t.Errorf("PostPolicy and viewFee declare %+v", declared)
	}
}
