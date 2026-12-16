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
	ctx := context.Background()
	if Held[member](nil) != nil || source.Current(ctx) != nil || source.Current(source.With(ctx, nil)) != nil {
		t.Error("the engine holds a guest as a user")
	}
	if As[member](nil) != nil {
		t.Error("the host gets a user for a guest")
	}
}

func TestAUserCrossesTheSeamAsThePointerOfTheRequest(t *testing.T) {
	source := Of[member]()
	ann := &member{ID: "7"}
	held := source.Current(source.With(context.Background(), Held(ann)))
	if held == nil || As[member](held) != ann || source.Value(held) != (member{ID: "7"}) {
		t.Errorf("the user comes back as %v", held)
	}
	if found := HeldAll([]member{{ID: "1"}, {ID: "2"}}); len(found) != 2 || As[member](found[1]).ID != "2" {
		t.Errorf("the users come back as %v", found)
	}
}
