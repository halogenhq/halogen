package users

import (
	"context"
	"fmt"
	"strings"
	"testing"

	"go.laravel.com/auth"
	"go.laravel.com/middleware"
	"go.laravel.com/web"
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

type visitor struct{ member }

func TestAUserOfAnotherTypeIsNoGuest(t *testing.T) {
	defer func() {
		refusal := fmt.Sprint(recover())
		for _, name := range []string{"*users.member", "*users.visitor"} {
			if !strings.Contains(refusal, name) {
				t.Errorf("the seam answers a user of another type with %q, which doesn't name %s", refusal, name)
			}
		}
	}()
	As[member](Held(&visitor{}))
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

func TestAGuardOfAnotherTypeIsFoundInTheStack(t *testing.T) {
	source := Of[member]()
	own := web.Stack{middleware.EncryptCookies{}, auth.Session[member]{}, &auth.Session[member]{}}
	if !source.IsOnlyTypeOf(own) {
		t.Error("the type's own guard passes for another's")
	}
	for _, guard := range []web.Middleware{auth.Session[visitor]{}, &auth.Session[visitor]{}} {
		if source.IsOnlyTypeOf(append(own[:3:3], guard)) {
			t.Errorf("%T passes for the type's own guard", guard)
		}
	}
}
