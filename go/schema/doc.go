// Package schema holds the Go types of Halogen's wire: the schema that the builders emit and the
// props of every page, as contract/v1 describes them, written by hand on encoding/json/v2.
//
// A type is named after the contract's definition, and its fields after the definition's
// properties, with Go's initialisms (URL, ID, OAuth). The contract keeps a prop that may be absent
// apart from one that may be null, and so do the types:
//
//   - a required prop is a value, or a pointer when it may be null;
//   - a prop that may be absent but not null is a pointer, or a slice, map or enum, under omitzero;
//   - a prop that may be absent or null is a [Nullable], under omitzero, which writes nothing when
//     absent, null when null, and its value otherwise.
//
// The built-in components, columns and filters that Go builds are types with their component tag,
// [BuiltinComponent], [BuiltinColumn] and [BuiltinFilter]. A form, an infolist or a table holds the
// open [Component], [Column] and [Filter], whose props pass through as JSON, as a plugin's
// component does. A value that stays opaque, such as a record's attribute, is a jsontext.Value.
//
// A release may add an optional field to any type here, and a constant to an enum, so name the fields
// of a literal.
//
// It also holds the enums that a builder takes and the server alone reads, such as [FileVisibility],
// so that no builder imports another for them.
//
// The module embeds its own copy of the contract, contract/v1, which [Contract] serves under
// [ContractBase] and CI holds identical to the repository's. The contract's suite in this package's
// tests validates every case of the schema corpus and every presence case against it, and reads and
// writes each one through these types as the same JSON.
package schema
