package users

import (
	"context"
	"testing"
)

type member struct{ ID string }

func (m member) AuthIdentifier() string  { return m.ID }
func (member) AuthPassword() string      { return "" }
func (member) AuthRememberToken() string { return "" }

// A nil *member in an auth.Authenticatable is not a nil interface, which the engine asks for.
func TestAGuestCrossesTheSeamAsNoUser(t *testing.T) {
	source := Of[member]()
	if Held[member](nil) != nil || source.Current(source.With(context.Background(), nil)) != nil {
		t.Error("the engine holds a guest as a user")
	}
	if As[member](nil) != nil {
		t.Error("the host gets a user for a guest")
	}
}

func TestAUserCrossesTheSeamAsItsType(t *testing.T) {
	source := Of[member]()
	held := source.Current(source.With(context.Background(), Held(&member{ID: "7"})))
	if user := As[member](held); user == nil || user.ID != "7" || source.Value(held) != (member{ID: "7"}) {
		t.Errorf("the user comes back as %v", held)
	}
	if found := HeldAll([]member{{ID: "1"}, {ID: "2"}}); len(found) != 2 || As[member](found[1]).ID != "2" {
		t.Errorf("the users come back as %v", found)
	}
}
