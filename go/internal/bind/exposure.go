package bind

import (
	"reflect"
	"slices"
	"strings"

	"go.laravel.com/rate"

	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/internal/names"
)

// ActionRef names an action by its type, as an access's Action[A] does.
type ActionRef struct {
	// Type is the type of a host's action, nil for a built-in.
	Type reflect.Type
	// Name is the action's name: a built-in's, and what the naming rule gives
	// a host's type until the resource or the panel that runs it resolves the
	// name that it declares.
	Name string
}

// The package of the built-ins, whose types' names end in Action.
const actionPackage = "halogenhq.dev/halogen/action"

// ActionRefOf returns the reference to the action type t.
func ActionRefOf(t reflect.Type) ActionRef {
	name := names.Kebab(TypeName(t))
	if t.PkgPath() != actionPackage {
		return ActionRef{Type: t, Name: name}
	}

	return ActionRef{Name: strings.TrimSuffix(strings.TrimSuffix(name, "-action"), "-bulk")}
}

// Find returns the action of actions that the reference names.
func (r ActionRef) Find(actions []*Action) (*Action, bool) {
	for _, action := range actions {
		if r.Type != nil && action.Type == r.Type || r.Type == nil && string(action.Builtin) == r.Name {
			return action, true
		}
	}

	return nil, false
}

// Interface is a way for a program to reach the records: the MCP server or
// the HTTP API.
type Interface int

// The interfaces.
const (
	InterfaceMCP Interface = iota
	InterfaceAPI
	// Interfaces is how many there are.
	Interfaces
)

// String returns the interface's name in a message, after "its".
func (i Interface) String() string {
	if i == InterfaceAPI {
		return "API"
	}

	return "MCP"
}

// Exposure is what a resource opens to an interface, whatever the credential's
// grant and the user's policies. The zero Exposure opens nothing.
type Exposure struct {
	// Description says what the records are, for a client's model.
	Description string
	Reads       bool
	Creates     bool
	Updates     bool
	Deletes     bool
	Actions     []ActionRef
	BulkActions []ActionRef
	// RelationManagers are the relation managers that the interface serves, by
	// their relation's name.
	RelationManagers []string
	// ExcludedFields are the columns that the interface neither shows nor
	// writes.
	ExcludedFields []string
	// Represent answers for a record with the host's own value in place of
	// the pages' projection, and Representation is that value's type.
	Represent      func(record any) any
	Representation reflect.Type
	// Input turns a write's body into the form's values, through the
	// function that names the form's field of a column, and InputType is the
	// body's type.
	Input     func(body []byte, field func(column string) (Input, bool)) (map[string]any, error)
	InputType reflect.Type
}

// IsOpen reports whether the resource opens anything.
func (e Exposure) IsOpen() bool {
	return e.Reads || e.Creates || e.Updates || e.Deletes || e.HasActions() || len(e.RelationManagers) > 0
}

// HasActions reports whether the resource opens an action.
func (e Exposure) HasActions() bool {
	return len(e.Actions)+len(e.BulkActions) > 0
}

// Excludes reports whether the interface leaves column out, or the column
// that a dotted name such as author.name starts with.
func (e Exposure) Excludes(column string) bool {
	first, _, _ := strings.Cut(column, ".")

	return slices.Contains(e.ExcludedFields, column) || slices.Contains(e.ExcludedFields, first)
}

// OperationKind is what a program asks to do with a resource.
type OperationKind int

// The operations.
const (
	// OperationDescribe reads what the resource takes and offers.
	OperationDescribe OperationKind = iota
	OperationList
	OperationRead
	OperationSearch
	OperationCreate
	OperationUpdate
	OperationDelete
	// OperationAction runs an action on a record, or on none.
	OperationAction
	OperationBulkAction
)

// Operation is what a program asks to do with a resource, with the name of the
// action that it runs.
type Operation struct {
	Kind   OperationKind
	Action string
}

// Scope returns the scope that the operation needs.
func (o Operation) Scope() ai.Scope {
	switch o.Kind {
	case OperationCreate, OperationUpdate:
		return ai.ScopeWrite
	case OperationDelete:
		return ai.ScopeDelete
	case OperationAction, OperationBulkAction:
		return ai.ScopeActions
	default:
		return ai.ScopeRead
	}
}

// Allows reports whether the resource opens operation to the interface.
func (e Exposure) Allows(operation Operation) bool {
	opens := func(actions []ActionRef) bool {
		return slices.ContainsFunc(actions, func(ref ActionRef) bool { return ref.Name == operation.Action })
	}
	switch operation.Kind {
	case OperationDescribe:
		return e.IsOpen()
	case OperationList, OperationRead, OperationSearch:
		return e.Reads
	case OperationCreate:
		return e.Creates
	case OperationUpdate:
		return e.Updates
	case OperationDelete:
		return e.Deletes
	case OperationAction:
		return opens(e.Actions)
	case OperationBulkAction:
		return opens(e.BulkActions)
	}

	return false
}

// MCP is the settings of a panel's MCP server.
type MCP struct {
	// AllowedOrigins are the origins beside the panel's own that may reach the
	// server, normalized.
	AllowedOrigins []string
	// RateLimit is how many calls a credential makes, and its user with every
	// credential, WriteRateLimit how many of them write.
	RateLimit, WriteRateLimit rate.Limit
	// Actions are the actions of the panel's pages that the server opens.
	Actions []ActionRef
}

// API is the settings of a panel's HTTP API.
type API struct {
	// RateLimit is how many calls a token makes, and its user with every
	// token, WriteRateLimit how many of them write.
	RateLimit, WriteRateLimit rate.Limit
	// Search serves the panel's global search.
	Search bool
	// Actions are the actions of the panel's pages that the API serves.
	Actions []ActionRef
}

// NormalizedOrigin returns origin as the server compares it.
func NormalizedOrigin(origin string) string {
	return strings.ToLower(strings.TrimRight(strings.TrimSpace(origin), "/"))
}

// Allows reports whether a request from origin may reach the server at
// panel's origin. A browser sends null for an origin that it hides.
func (m MCP) Allows(origin, panel string) bool {
	origin = NormalizedOrigin(origin)

	return origin != "null" && (origin == NormalizedOrigin(panel) || slices.Contains(m.AllowedOrigins, origin))
}

// AddActionRef returns refs with ref, once.
func AddActionRef(refs []ActionRef, ref ActionRef) []ActionRef {
	if slices.Contains(refs, ref) {
		return refs
	}

	return append(refs, ref)
}

// Columns returns the names of the probe's columns and relationships that
// fields point to, as a form and a record name them.
func (p *Probe) Columns(fields []any) ([]string, error) {
	var columns []string
	for _, field := range fields {
		column := ""
		if relation, err := p.Relation(field); err == nil {
			column = relation.Name
		} else {
			resolved, err := p.Resolve(field)
			if err != nil {
				return nil, err
			}
			column = resolved.Column
		}
		if !slices.Contains(columns, column) {
			columns = append(columns, column)
		}
	}

	return columns, nil
}
