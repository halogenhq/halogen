// Command hostbinders hands a resource a table and an action of its own
// types, which the compiler refuses, since only Halogen's builders bind:
// TestAHostsOwnTypeIsNoBuilder builds it.
package main

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
)

type table struct{}

// BindTable has the name of a builder's method, but no host can write its
// signature.
func (table) BindTable(probe any, title string) (any, error) { return nil, nil }

type publish struct{}

func main() {
	var _ halogen.TableSchema = table{}
	var _ action.Item = publish{}
}
