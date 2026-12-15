// Command wronguser lists a resource of the readers in a panel of the staff,
// which the compiler refuses: TestAResourceOfAnotherUserTypeDoesNotCompile
// builds it.
package main

import (
	"context"

	"halogenhq.dev/halogen"
)

type staff struct{}

func (staff) AuthIdentifier() string    { return "" }
func (staff) AuthPassword() string      { return "" }
func (staff) AuthRememberToken() string { return "" }

type reader struct{ staff }

type post struct {
	ID int64 `json:"id"`
}

func main() {
	allow := func(context.Context, *staff) error { return nil }
	halogen.NewPanel[staff]("admin", allow).Resources(halogen.NewResource[post, reader]())
}
