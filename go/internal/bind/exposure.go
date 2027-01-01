package bind

import (
	"net/http"
	"reflect"
	"slices"
	"strings"

	"halogenhq.dev/halogen/internal/mcpwire"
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

// Interface is a way for a program to reach the records: AI, as a client of
// the MCP server, the HTTP API, or the application's own code.
type Interface int

// The interfaces.
const (
	InterfaceAI Interface = iota
	InterfaceAPI
	// InterfaceProgram is the application's own code, to which a resource is
	// open whole: no access narrows it and no grant limits it.
	InterfaceProgram
	// Interfaces is how many there are.
	Interfaces
)

// String returns the interface's name in a message, after "its".
func (i Interface) String() string {
	return [...]string{InterfaceAI: "AI", InterfaceAPI: "API", InterfaceProgram: "program"}[i]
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
	// ActionTools are the tools of their own that some of Actions run with.
	ActionTools []ActionTool
	// RelationManagers are the relation managers that the interface serves, by
	// their relation's name.
	RelationManagers []string
	// KeptOut is what the interface neither shows nor writes, or nil.
	KeptOut *KeptOut
	// DiscussionFields are the columns that the assistant reads in the
	// record's discussion, nil where nobody asks it there.
	DiscussionFields []Field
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

// ActionTool is the tool of its own that an action runs with for AI: words
// that tell the model what it does, and an input that the model fills in
// place of the action's modal.
type ActionTool struct {
	Action      ActionRef
	Description string
	// Input is nil for a tool that takes the modal's input.
	Input *ActionInput
}

// ActionInput is an input that a client fills in place of an action's
// modal, which turns into the modal's.
type ActionInput struct {
	// Type is the client's input's type, and Modal the type of the modal's
	// input that Decode turns it into.
	Type, Modal reflect.Type
	// Decode reads a client's input, as JSON, and returns the modal's.
	Decode func(input []byte) ([]byte, error)
}

// ActionTool returns the tool of its own that the action named name runs
// with, if it has one.
func (e Exposure) ActionTool(name string) (ActionTool, bool) {
	index := slices.IndexFunc(e.ActionTools, func(tool ActionTool) bool { return tool.Action.Name == name })
	if index < 0 {
		return ActionTool{}, false
	}

	return e.ActionTools[index], true
}

// KeptOut is what an interface keeps from its clients: the columns and the
// relationships that an access's WithoutFields names, and the belongs-to
// relationships whose foreign key is one of them, since the related record
// tells whom the key names. A nil KeptOut keeps nothing out.
type KeptOut struct {
	// Fields are the names that WithoutFields gave.
	Fields []string
	// The relationships whose records, columns and aggregates stay out.
	relations []string
}

// Holds reports whether k keeps name out: a column, the column that a dotted
// name such as author.name starts with, or what shows a relationship, such as
// author__name or comments_count.
func (k *KeptOut) Holds(name string) bool {
	if k == nil {
		return false
	}
	first, _, _ := strings.Cut(name, ".")

	return slices.Contains(k.Fields, name) || slices.Contains(k.Fields, first) ||
		slices.ContainsFunc(k.relations, func(relation string) bool { return ShowsRelation(name, relation) })
}

// ShowsRelation reports whether name is the one under which a record holds
// relation's records, as author does, one of their columns, as author__name
// does, or an aggregate of them, as comments_count, comments_sum_votes and
// comments_trend_created_at do.
func ShowsRelation(name, relation string) bool {
	value, ok := strings.CutPrefix(name, relation)
	if !ok {
		return false
	}
	switch value {
	case "", "_count", "_exists":
		return true
	}

	return slices.ContainsFunc([]string{".", "__", "_sum_", "_avg_", "_min_", "_max_", "_trend_"}, func(start string) bool { return strings.HasPrefix(value, start) })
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
	// OperationRelationship links records to a record through a relation
	// manager, or unlinks them.
	OperationRelationship
)

// Operation is what a program asks to do with a resource, with the name of the
// action that it runs or of the relation that it changes.
type Operation struct {
	Kind   OperationKind
	Action string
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
	case OperationRelationship:
		return slices.Contains(e.RelationManagers, operation.Action)
	}

	return false
}

// MCP is the settings of a panel's MCP server.
type MCP struct {
	// AllowedOrigins are the origins beside the panel's own that may reach the
	// server, normalized.
	AllowedOrigins []string
	// RateLimit is how many calls a user makes a minute across their credentials,
	// WriteRateLimit how many of them write.
	RateLimit, WriteRateLimit int
	// Actions are the actions of the panel and of its pages that the server
	// opens.
	Actions []ActionRef
	// WithoutScreens is whether no client draws the panel's screens.
	WithoutScreens bool
	// Instructions are the host's words for the model, which follow Halogen's.
	Instructions string
	// Serve answers a request with server, over the transport that only a
	// host with an MCP server links.
	Serve func(w http.ResponseWriter, r *http.Request, server mcpwire.Server)
}

// API is the settings of a panel's HTTP API.
type API struct {
	// RateLimit is how many calls a user makes a minute across their tokens,
	// WriteRateLimit how many of them write.
	RateLimit, WriteRateLimit int
	// Search serves the panel's global search.
	Search bool
	// Actions are the actions of the panel and of its pages that the API
	// serves.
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

// KeptOut returns what keeping the columns and the relationships that fields
// point to out of an interface leaves out, or nil for no field.
func (p *Probe) KeptOut(fields []any) (*KeptOut, error) {
	if len(fields) == 0 {
		return nil, nil
	}
	kept := &KeptOut{}
	for _, field := range fields {
		name := ""
		if relation, err := p.Relation(field); err == nil {
			name = relation.Name
			kept.relations = append(kept.relations, name)
		} else {
			resolved, err := p.Resolve(field)
			if err != nil {
				return nil, err
			}
			name = resolved.Column
		}
		if !slices.Contains(kept.Fields, name) {
			kept.Fields = append(kept.Fields, name)
		}
	}
	for relation := range BelongsTo(p.Type()) {
		if slices.Contains(kept.Fields, relation.ForeignKey) && !slices.Contains(kept.relations, relation.Name) {
			kept.relations = append(kept.relations, relation.Name)
		}
	}

	return kept, nil
}
