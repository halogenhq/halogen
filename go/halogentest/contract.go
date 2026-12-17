package halogentest

import "halogenhq.dev/halogen/internal/contract"

// Validate reports where value, JSON, isn't what the contract's definition describes, such as
// "pages.schema.json#/$defs/ResourcesIndexProps": nil when it is.
func Validate(definition string, value []byte) error {
	return contract.Validate(definition, value)
}
