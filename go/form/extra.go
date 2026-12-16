package form

import (
	"context"
	"fmt"
	"reflect"

	"halogenhq.dev/halogen/internal/bind"
)

// Extra returns the extra input of the form that a resource's or a relation
// manager's FormWithExtra declares, for a hook of the write or of the fill
// on ctx: what the user entered in the fields that no column of the record
// stores, such as whether to email the customer:
//
//	resource.AfterCreate(func(ctx context.Context, order *models.Order) error {
//		if !form.Extra[OrderInput](ctx).SendConfirmation {
//			return nil
//		}
//		return mail.To(order.Email).Queue(ctx, mails.OrderConfirmed(order))
//	})
//
// On a create, a field that the request leaves out holds its default. One
// that a save leaves out, or that an expression or an ability hides, holds
// its Go zero value, and so does every field in an import and in Replicate,
// which show no form. A mutation hook changes what the later hooks receive
// through the pointer, and MutateBeforeFill gives the edit page a value with
// the data's Set.
//
// Extra panics outside the hooks of such a form, and for another type than
// its input's, as auth.User does for another user's.
func Extra[I any](ctx context.Context) *I {
	extra := bind.ExtraOf(ctx)
	input, ok := extra.(*I)
	if !ok {
		if extra == nil {
			panic(fmt.Sprintf("halogen: the context carries no extra input: call form.Extra[%s] in a create, save or fill hook of a form that FormWithExtra sets", reflect.TypeFor[I]()))
		}
		panic(fmt.Sprintf("halogen: the form's extra input is a %T, not a *%s", extra, reflect.TypeFor[I]()))
	}

	return input
}
