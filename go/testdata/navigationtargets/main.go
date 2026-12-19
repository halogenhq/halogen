// Command navigationtargets hands the navigation items a name where they
// take a panel's resource, page or cluster, which the compiler refuses:
// TestANavigationItemTakesAPanelsMember builds it.
package main

import "halogenhq.dev/halogen/navigation"

func main() {
	navigation.NewResourceItem("posts")
	navigation.NewPageItem("settings")
	navigation.NewClusterItem("website")
	navigation.NewItem("Reports").ParentItem("posts")
}
