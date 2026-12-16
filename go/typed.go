package halogen

import "go.laravel.com/auth"

// Typed declares what a panel of the users U shows, for an application that
// names its user type once, in [For].
type Typed[U auth.Authenticatable] struct{}

// For returns the constructors of what a panel of the users U shows, which
// an application keeps beside its panel and calls in place of naming U
// again:
//
//	var panels = halogen.For[models.User]()
//
//	func Posts() *halogen.Resource[models.Post, models.User] {
//		return panels.NewResource[models.Post]().Policy(policies.Posts()).Table(postsTable)
//	}
//
// An application with two user types keeps one for each. A plugin, which
// doesn't know the type, calls For with its own type parameter:
//
//	halogen.For[U]().NewResource[Redirect]()
//
// A constructor that learns U from its argument, such as [NewPanel] and
// [NewPage] from an ability, is a function of the package.
func For[U auth.Authenticatable]() Typed[U] { return Typed[U]{} }
