package discussions_test

import (
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/discussions"
)

type member struct {
	ID   int64  `json:"id"`
	Name string `json:"name"`
}

func (m member) AuthIdentifier() string    { return "" }
func (m member) AuthPassword() string      { return "" }
func (m member) AuthRememberToken() string { return "" }

var _ halogen.DiscussionStore[member] = discussions.New[member]("halogen_discussion_messages")

func TestTheDiscussionsNameTheirTableAndASearchedColumn(t *testing.T) {
	for _, store := range []*discussions.Discussions[member]{
		discussions.New[member](""),
		discussions.New[member]("halogen_discussion_messages").Search(),
	} {
		if _, err := laravel.New(laravel.Options{Packages: []laravel.Package{store}}); err == nil {
			t.Error("the application starts with discussions that name no table or no searched column")
		}
		if store.IsRegistered() {
			t.Error("discussions that failed to register count as registered")
		}
	}
}

func TestAnApplicationThatListsTheDiscussionsRegistersThem(t *testing.T) {
	store := discussions.New[member]("halogen_discussion_messages")
	laraveltest.New(t, laravel.Options{Packages: []laravel.Package{store}})
	if !store.IsRegistered() {
		t.Error("the listed discussions don't count as registered")
	}
}
