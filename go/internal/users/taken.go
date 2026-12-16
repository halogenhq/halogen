package users

import (
	"fmt"
	"reflect"
	"slices"
)

// Taken holds the user types that an item's functions take. An item such as
// a navigation item is declared without the type of the panel's users, which
// each of its functions brings, so the panel checks them before it calls one.
type Taken struct{ types []reflect.Type }

// Add records that a function of the item takes a *U.
func (t *Taken) Add[U any]() {
	if user := reflect.TypeFor[U](); !slices.Contains(t.types, user) {
		t.types = append(t.types, user)
	}
}

// Check refuses an item with a function that takes another type than user,
// the panel's, with what follows the item's name in an error.
func (t Taken) Check(user reflect.Type) error {
	for _, taken := range t.types {
		if taken != user {
			return fmt.Errorf("takes the user type %s, not the panel's, %s: write its functions over *%s", taken, user, user)
		}
	}

	return nil
}
