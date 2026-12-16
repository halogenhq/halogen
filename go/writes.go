package halogen

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"hash/fnv"
	"maps"
	"net/http"
	"reflect"
	"slices"
	"strconv"
	"strings"

	"go.laravel.com/auth"
	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/rate"
	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/internal/upload"
	"halogenhq.dev/halogen/internal/validate"
	"halogenhq.dev/halogen/internal/wire"
	"halogenhq.dev/halogen/schema"
)

// ConflictError is a save that another save overtook: the record changed
// since the version that the save carries, so the save wrote nothing. The
// edit page receives Conflict as its conflict flash, and its form merges the
// other save's values.
type ConflictError struct {
	Conflict schema.Conflict
}

// Error says that the record changed.
func (e *ConflictError) Error() string {
	return "halogen: the record changed since the version that the save carries"
}

// A create that links records, writes related ones or stores files runs in a transaction, with its hooks and its event,
// so that a write that fails creates nothing and the files end as the record does.
func (r *resource) store(req *web.Request) (any, error) {
	if r.records != nil {
		return r.createStored(req)
	}
	if _, precognitive := precognitionOf(req); precognitive || !r.links() && !hasChildren(r.inputs) && !r.takesFiles(req) && !r.undoesReplaced(req, r.createRecord != nil) {
		return r.insert(req)
	}

	var record any
	err := db.Transaction(req, func(ctx context.Context) error {
		var err error
		record, err = r.insert(req.WithContext(ctx))
		return err
	})

	return record, err
}

func (r *resource) insert(req *web.Request) (_ any, err error) {
	record := r.model.New()
	written, err := r.validate(req, schema.OperationCreate, nil)
	if err != nil {
		return nil, err
	}
	stored, err := r.storeFiles(req, &written, nil)
	if err != nil {
		return nil, err
	}
	defer func() { stored.Settle(req, err) }()
	if err := r.fillOnCreate(req, &written); err != nil {
		return nil, err
	}
	req = written.hooked(req)
	if r.mutateBeforeCreate != nil {
		values := r.formValues(&written, schema.OperationCreate)
		if err := r.mutateBeforeCreate(req, written.scratch.Interface(), values, nil); err != nil {
			return nil, err
		}
		if values.Err != nil {
			return nil, fmt.Errorf("halogen: the %s resource's MutateBeforeCreate: %w", r.labels.Slug, values.Err)
		}
		written.inputs = values.Written
	}
	if r.beforeCreate != nil {
		if err := r.beforeCreate(req); err != nil {
			return nil, err
		}
	}
	r.apply(record, written)
	if tenant, ok := tenantOf(req); ok && r.ownerField != nil {
		if err := setField(reflect.ValueOf(record).Elem().FieldByIndex(r.ownerField.Index), tenant.Key); err != nil {
			return nil, fmt.Errorf("halogen: the %s resource's tenant's column: %w", r.labels.Slug, err)
		}
	}
	if r.relation != nil && r.relation.fill != nil {
		if err := r.relation.fill(record); err != nil {
			return nil, fmt.Errorf("halogen: the %s relation manager's foreign key: %w", r.labels.Slug, err)
		}
	}
	// A replaced create may write before it fails.
	stored.Hold(req)
	if r.createRecord == nil {
		if err := r.model.Create(req, record); err != nil {
			return nil, err
		}
	} else {
		created, err := r.createRecord(req, record)
		if err != nil {
			return nil, err
		}
		if created == nil {
			return nil, fmt.Errorf("halogen: the %s resource's create returned no record", r.labels.Slug)
		}
		record = created
	}
	if err := r.attachTenant(req, record); err != nil {
		return nil, err
	}
	if r.createRecord != nil {
		if err := r.keepsTenant(req, record); err != nil {
			return nil, err
		}
	}
	if r.relation != nil && r.relation.created != nil {
		key, err := model.RouteKey(record, r.keyColumn)
		if err != nil {
			return nil, err
		}
		// A replaced create may return a record that the owner has already.
		related := false
		if r.createRecord != nil {
			if related, err = r.relation.related().Where(r.keyColumn, "=", key).Exists(req); err != nil {
				return nil, err
			}
		}
		if !related {
			if err := r.relation.created(req, key); err != nil {
				return nil, err
			}
		}
	}
	relatedChanges, err := r.link(req, record, written, nil)
	if err != nil {
		return nil, err
	}
	childChanges, err := r.writeChildren(req, record, written, true)
	if err != nil {
		return nil, err
	}
	relatedChanges = append(relatedChanges, childChanges...)
	if r.afterCreate != nil {
		if err := r.afterCreate(req, record); err != nil {
			return nil, err
		}
	}
	changes, err := r.changes(nil, record, written)
	if err != nil {
		return nil, err
	}
	key, err := model.RouteKey(record, r.keyColumn)
	if err != nil {
		return nil, err
	}

	return record, dispatchWrite(req, RecordCreated{
		Panel:    panelOf(req),
		Resource: r.labels.Slug,
		Key:      key,
		Actor:    auth.ID(req),
		Changes:  append(changes, relatedChanges...),
	})
}

// A version, a form that may lock, a link, a related record, a file or a tree's check needs the transaction, which reads
// the record again, locked, for a version or a form that may lock.
func (r *resource) update(req *web.Request, record any) error {
	if r.records != nil {
		return r.updateStored(req, record)
	}
	sent, ok, err := sentVersion(req)
	if err != nil {
		return err
	}
	if err := r.checkFormLock(req, record); err != nil {
		return err
	}
	// Validating isn't saving, so a save since the page opened is no
	// conflict yet.
	_, precognitive := precognitionOf(req)
	checked := ok && !r.withoutVersionCheck && !precognitive
	locks := checked || r.formLocked != nil && !precognitive
	replaced, _ := req.Context().Value(replacedWriteKey{}).(replacedWrite)
	if !locks && (precognitive || !r.links() && !hasChildren(r.inputs) && !r.hasTree() && !r.takesFiles(req) && !r.undoesReplaced(req, r.replacedSave != nil || replaced.save != nil)) {
		return r.saveForm(req, record)
	}

	return db.Transaction(req, func(ctx context.Context) error {
		req := req.WithContext(ctx)
		if !locks {
			return r.saveForm(req, record)
		}
		key, err := model.RouteKey(record, r.keyColumn)
		if err != nil {
			return err
		}
		current, err := r.includingTrash(req).Where(r.keyColumn, "=", key).LockForUpdate().First(req)
		if err != nil {
			return err
		}
		if err := r.loadLinks(req, current); err != nil {
			return err
		}
		// No other save changes or deletes the related records that the
		// version holds before this one writes its items.
		if err := loadChildren(req, r.inputs, current, checked); err != nil {
			return err
		}
		// A save that came first may have taken the record out of the user's
		// reach, or locked its form.
		if err := r.authorize(req, schema.RecordAbilityUpdate, current); err != nil {
			return err
		}
		if err := r.checkFormLock(req, current); err != nil {
			return err
		}
		if checked {
			version, same, err := r.sameVersion(req, current, sent)
			if err != nil {
				return err
			}
			if !same {
				theirs, err := r.editAttributes(current)
				if err != nil {
					return err
				}
				access, err := bind.ResolveAccess(req, r.inputs)
				if err != nil {
					return err
				}
				access.Hide(theirs)
				return &ConflictError{Conflict: schema.Conflict{Theirs: theirs, Version: version}}
			}
		}
		r.model.Set(record, current)

		return r.saveForm(req, record)
	})
}

func (r *resource) checkFormLock(ctx context.Context, record any) error {
	reason, err := r.formLockReason(ctx, record)
	if err != nil {
		return err
	}
	if reason != "" {
		return web.Errorf(http.StatusConflict, "%s", reason)
	}

	return nil
}

func (r *resource) saveForm(req *web.Request, record any) (err error) {
	written, err := r.validate(req, schema.OperationEdit, record)
	if err != nil {
		return err
	}
	stored, err := r.storeFiles(req, &written, record)
	if err != nil {
		return err
	}
	defer func() { stored.Settle(req, err) }()
	req = written.hooked(req)
	if r.mutateBeforeSave != nil {
		values := r.formValues(&written, schema.OperationEdit)
		if err := r.mutateBeforeSave(req, written.scratch.Interface(), values, record); err != nil {
			return err
		}
		if values.Err != nil {
			return fmt.Errorf("halogen: the %s resource's MutateBeforeSave: %w", r.labels.Slug, values.Err)
		}
		written.inputs = values.Written
	}
	if r.beforeSave != nil {
		if err := r.beforeSave(req, record); err != nil {
			return err
		}
	}
	before := r.model.Copy(record)
	linkChanges, err := r.link(req, record, written, before)
	if err != nil {
		return err
	}
	// Update writes the values that differ from record's fields, and reads
	// them back into record.
	values := db.Values{}
	for _, input := range written.inputs {
		values[input.Field.Column] = written.scratch.Elem().FieldByIndex(input.Field.Index).Interface()
	}
	switch {
	case r.versionField != nil:
		current := reflect.ValueOf(record).Elem().FieldByIndex(r.versionField.Index)
		next := reflect.New(current.Type()).Elem()
		next.SetInt(current.Int() + 1)
		values[r.versionField.Column] = next.Interface()
	case r.updatedAt != nil && len(linkChanges) > 0:
		// Update touches updated_at only when a column changes, and a save
		// that changes links alone must still move the version that
		// updated_at gives, or another save from the same version would
		// overwrite its links.
		values[r.updatedAt.Column] = date.Now(req).UTC().Truncate(db.From(req).TimePrecision())
	}
	stored.Hold(req)
	if err := r.save(req, record, before, values); err != nil {
		return err
	}
	childChanges, err := r.writeChildren(req, record, written, false)
	if err != nil {
		return err
	}
	if r.afterSave != nil {
		if err := r.afterSave(req, record); err != nil {
			return err
		}
	}
	changes, err := r.changes(before, record, written)
	if err != nil {
		return err
	}
	changes = slices.Concat(changes, linkChanges, childChanges)
	if len(changes) == 0 {
		return nil
	}
	key, err := model.RouteKey(record, r.keyColumn)
	if err != nil {
		return err
	}

	return dispatchWrite(req, RecordUpdated{Panel: panelOf(req), Resource: r.labels.Slug, Key: key, Actor: auth.ID(req), Changes: changes})
}

// The built-in Edit's SaveFunc or Delete's DeleteFunc, in place of the model's write.
type replacedWrite struct {
	save   func(ctx context.Context, record any, values db.Values) error
	delete func(ctx context.Context, record any) error
}

type replacedWriteKey struct{}

func replacingWrite(r *web.Request, write replacedWrite) *web.Request {
	return r.WithContext(context.WithValue(r.Context(), replacedWriteKey{}, write))
}

// The write that replaces the model's runs outside the replacement, so that its own saves write the model.
func (r *resource) save(ctx context.Context, record, before any, values db.Values) error {
	write := r.replacedSave
	if replaced, _ := ctx.Value(replacedWriteKey{}).(replacedWrite); replaced.save != nil {
		write = replaced.save
	}
	if write == nil {
		return r.model.Update(ctx, record, values)
	}
	if err := write(context.WithValue(ctx, replacedWriteKey{}, nil), record, values); err != nil {
		return err
	}
	if err := r.advanceVersion(ctx, record, before, values); err != nil {
		return err
	}

	return r.keepsTenant(ctx, record)
}

// A replaced save that leaves the version where it was would let a save from that version overwrite it.
func (r *resource) advanceVersion(ctx context.Context, record, before any, values db.Values) error {
	if r.versionField == nil {
		return nil
	}
	current := reflect.ValueOf(record).Elem().FieldByIndex(r.versionField.Index)
	if !current.Equal(reflect.ValueOf(before).Elem().FieldByIndex(r.versionField.Index)) {
		return nil
	}

	return r.model.Update(ctx, record, db.Values{r.versionField.Column: values[r.versionField.Column]})
}

// A replaced write that keepsTenant refuses has run already, so a transaction undoes it.
func (r *resource) undoesReplaced(ctx context.Context, replaced bool) bool {
	_, ok := tenantOf(ctx)

	return replaced && ok && r.ownedBy != nil
}

// A replaced write decides the record's owner, so its record is looked up among the tenant's.
func (r *resource) keepsTenant(ctx context.Context, record any) error {
	current, ok := tenantOf(ctx)
	if !ok || r.ownedBy == nil {
		return nil
	}
	key, err := model.RouteKey(record, r.keyColumn)
	if err != nil {
		return err
	}
	owned, err := r.tenantScope(r.model.Query(), current.Key).Where(r.keyColumn, "=", key).Exists(ctx)
	if err != nil {
		return err
	}
	if !owned {
		return auth.Allow(false)
	}

	return nil
}

func (r *resource) destroy(ctx context.Context, record any) error {
	if r.beforeDelete != nil {
		if err := r.beforeDelete(ctx, record); err != nil {
			return err
		}
	}
	var err error
	if write, _ := ctx.Value(replacedWriteKey{}).(replacedWrite); write.delete != nil {
		err = write.delete(context.WithValue(ctx, replacedWriteKey{}, nil), record)
	} else {
		err = r.deleteRecord(ctx, record)
	}
	if err != nil {
		return err
	}
	key, err := r.recordKeyOf(record)
	if err != nil {
		return err
	}
	if err := r.dispatchDeleted(ctx, record, key); err != nil {
		return err
	}
	if r.afterDelete != nil {
		return r.afterDelete(ctx, record)
	}

	return nil
}

// A hook sets any of the form's columns but a relationship's, whose links and related records are the request's.
func (r *resource) formValues(written *written, operation schema.Operation) *bind.FormValues {
	return &bind.FormValues{Written: written.inputs, Extra: written.extra, Filled: written.filled, Field: func(column string) (bind.Input, bool) {
		input, ok := r.input(column, operation)

		return input, ok && input.Link == nil && input.Children == nil && !input.Field.Extra
	}}
}

type written struct {
	scratch reflect.Value
	inputs  []bind.Input
	// The pointer to the form's extra input, or nil, and its fields that the request sent.
	extra    any
	filled   []string
	links    []linked
	children []childList
}

func (w *written) of(field bind.Field) reflect.Value {
	if field.Extra {
		return reflect.ValueOf(w.extra).Elem().FieldByIndex(field.Index)
	}

	return w.scratch.Elem().FieldByIndex(field.Index)
}

type linked struct {
	field string
	link  *bind.Link
	keys  []string
}

func (r *resource) links() bool {
	if r.relation != nil && r.relation.created != nil {
		return true
	}

	return slices.ContainsFunc(r.inputs, func(input bind.Input) bool { return input.Link != nil })
}

// An import's file holds no uploads.
func (r *resource) takesFiles(ctx context.Context) bool {
	return ctx.Value(importedKey{}) == nil && slices.ContainsFunc(r.inputs, upload.TakesUploads)
}

// The check reads the tree with its rows locked.
func (r *resource) hasTree() bool {
	return slices.ContainsFunc(r.inputs, func(input bind.Input) bool { return input.TreeNode != nil })
}

// Each change lists its keys in their order, for the write's event.
func (r *resource) link(ctx context.Context, record any, written written, before any) ([]FieldChange, error) {
	if len(written.links) == 0 {
		return nil, nil
	}
	old := schema.ResourceRecord{}
	if before != nil {
		var err error
		if old, err = r.editAttributes(before); err != nil {
			return nil, err
		}
	}
	changed := map[string]bool{}
	relations := make([]string, len(written.links))
	for i, linked := range written.links {
		keys, err := linked.link.Keys(linked.keys)
		if err != nil {
			return nil, err
		}
		synced, err := r.model.Sync(ctx, record, linked.link.Relation, keys)
		if err != nil {
			return nil, err
		}
		changed[linked.field] = before == nil || synced
		relations[i] = linked.link.Relation
	}
	if err := r.model.Load(ctx, record, relations...); err != nil {
		return nil, err
	}
	current, err := r.editAttributes(record)
	if err != nil {
		return nil, err
	}
	var changes []FieldChange
	for _, linked := range written.links {
		if !changed[linked.field] {
			continue
		}
		change := FieldChange{Field: linked.field, Old: jsontext.Value("null"), New: current[linked.field]}
		if before != nil {
			change.Old = old[linked.field]
		}
		changes = append(changes, change)
	}

	return changes, nil
}

// A field that the user may not write, or that an expression hides or disables, submits nothing, whatever the request holds.
func (r *resource) validate(req *web.Request, operation schema.Operation, record any) (written, error) {
	action := "update"
	if operation == schema.OperationCreate {
		action = "store"
	}
	req, span := newTrace(r, action).start(req, "validate")
	defer span.End()
	fields := imported(req, r.inputs)
	validate.Clean(req, fields, operation, "")
	input, err := req.Bind[map[string]any]()
	if err != nil {
		return written{}, err
	}
	if err := validate.ItemsForProcessing(fields, input); err != nil {
		return written{}, err
	}
	access, err := bind.ResolveAccess(req, fields)
	if err != nil {
		return written{}, err
	}
	var stored schema.ResourceRecord
	if record != nil {
		if stored, err = wire.Record(record); err != nil {
			return written{}, err
		}
	}
	if operation == schema.OperationEdit {
		locked, err := r.isDisabledFor(stored)
		if err != nil {
			return written{}, err
		}
		if locked {
			access = access.LockAll(fields)
		}
		// A section's save writes the fields it sends alone.
		if savesSection(req) {
			access = access.LockAll(slices.DeleteFunc(slices.Clone(fields), func(field bind.Input) bool {
				_, sent := input[field.Field.Column]
				return sent
			}))
		}
	}
	var defaults map[int]jsontext.Value
	if operation == schema.OperationCreate {
		if defaults, err = r.defaults(req, input); err != nil {
			return written{}, err
		}
	}
	values, err := r.startValues(input, operation, stored, defaults)
	if err != nil {
		return written{}, err
	}
	precognition, precognitive := precognitionOf(req)
	states, unsettled, settled := bind.ResolveStates(fields, values, operation, access)
	if !settled {
		var invalid validation.Errors
		for _, column := range unsettled {
			if field, ok := r.input(column, operation); ok && (!precognitive || precognition.validates(column)) {
				invalid.Add(column, fmt.Sprintf("The %s field's expressions never settle.", field.AttributeIn(req)))
			}
		}
		return written{}, &web.InputError{Fields: invalid}
	}

	target := validate.Wire(fields, operation)
	var rules []validation.FieldRules
	var inputs, defaulted, listed []int
	var validated []bind.Input
	for i, field := range fields {
		column := field.Field.Column
		if !field.Writes(operation) || access.IsLocked(column) || states.IsExcluded(column) || field.Field.Extra && formless(req) {
			continue
		}
		if precognitive && !precognition.validates(column) {
			continue
		}
		validated = append(validated, field)
		listed = append(listed, i)
		_, sent := input[column]
		if _, ok := defaults[i]; ok {
			defaulted = append(defaulted, i)
			continue
		}
		own := slices.Clone(field.RulesOn(operation, states.IsRequired(column)))
		if field.Unique {
			own = append(own, r.unique(req, field, record))
		}
		rule, err := r.chosen(req, field, record)
		if err != nil {
			return written{}, err
		}
		if rule != nil {
			own = append(own, rule)
		}
		for _, extra := range r.columnRules[column] {
			rules, err := extra(req, record)
			if err != nil {
				return written{}, err
			}
			own = append(own, rules...)
		}
		rules = append(rules, validate.Field{Ptr: target.Elem().Field(i).Addr().Interface(), Rules: validate.WithMessages(own, field.MessagesIn(req)), Label: field.AttributeIn(req)})
		if sent || operation == schema.OperationCreate {
			inputs = append(inputs, i)
		}
	}
	if err := validate.Items(r.withHeldItems(req, record), fields, listed, target, operation, validate.Into(req, target.Interface(), rules...)); err != nil {
		// The binder reports a value of the wrong type whatever the rules,
		// and binds every field, which the rules of the named fields may
		// read.
		if err = precognition.failuresOf(err); err != nil {
			return written{}, err
		}
	}
	submitted, err := submittedItems(req, fields, input, operation)
	if err != nil {
		return written{}, err
	}
	if err := precognition.failuresOf(r.checkDependentOptions(req, choicesToCheck(req, fields, validated), submitted, stored)); err != nil {
		return written{}, err
	}
	if err := precognition.failuresOf(r.checkSearchResults(req, choicesToCheck(req, fields, validated), submitted, stored)); err != nil {
		return written{}, err
	}
	if precognitive {
		return written{}, r.stepValidation(req, operation, precognition, input)
	}
	if err := checkCurrentPasswords(req, validated, input); err != nil {
		return written{}, err
	}
	for _, i := range defaulted {
		if err := json.Unmarshal(defaults[i], target.Elem().Field(i).Addr().Interface()); err != nil {
			return written{}, fmt.Errorf("halogen: the default of the %s resource's %s field: %w", r.labels.Slug, fields[i].Field.Column, err)
		}
		inputs = append(inputs, i)
	}
	result := written{scratch: reflect.ValueOf(r.model.New())}
	if r.newExtra != nil {
		result.extra = r.newExtra()
	}
	for _, i := range inputs {
		field, value := fields[i], target.Elem().Field(i)
		column := result.of(field.Field)
		switch {
		case field.CurrentPassword:
			continue
		case field.Link != nil:
			result.links = append(result.links, linked{field: field.Field.Column, link: field.Link, keys: value.Interface().([]string)})
			continue
		case field.Dehydrate != nil:
			if err := field.Dehydrate(value, column); err != nil {
				return written{}, fmt.Errorf("halogen: the %s resource's %s field: %w", r.labels.Slug, field.Field.Column, err)
			}
		default:
			column.Set(value)
		}
		if field.Field.Extra {
			result.filled = append(result.filled, field.Field.Column)
			continue
		}
		if field.Children != nil {
			items, _ := value.Interface().([]any)
			result.children = append(result.children, childList{input: field, items: items})
			continue
		}
		result.inputs = append(result.inputs, field)
	}

	return result, nil
}

// Five tries a minute, under the user's counter in the panel.
func checkCurrentPasswords(req *web.Request, fields []bind.Input, input map[string]any) error {
	var invalid validation.Errors
	for _, field := range fields {
		password, _ := input[field.Field.Column].(string)
		if !field.CurrentPassword || password == "" {
			continue
		}
		if _, err := rate.Attempt(req, currentPasswordKey(req), currentPasswordLimit); err != nil {
			return err
		}
		if !auth.CheckPassword(req, password) {
			// Laravel for Go's wording of its own current password rule.
			invalid.Add(field.Field.Column, "The password is incorrect.")
		}
	}
	if len(invalid) == 0 {
		return nil
	}

	return &web.InputError{Fields: invalid}
}

func (r *resource) input(column string, operation schema.Operation) (bind.Input, bool) {
	found, ok := bind.Input{}, false
	for _, field := range r.inputs {
		if field.Field.Column != column {
			continue
		}
		if field.Writes(operation) {
			return field, true
		}
		if !ok {
			found, ok = field, true
		}
	}

	return found, ok
}

// An edit that keeps a select's values and its parents' isn't checked, as the options may have changed since.
func (r *resource) checkDependentOptions(ctx context.Context, inputs []bind.Input, input map[string]any, stored schema.ResourceRecord) error {
	current := func(column string) (any, bool) {
		if value, ok := input[column]; ok {
			return value, true
		}
		var value any
		if start, ok := stored[column]; ok && json.Unmarshal(start, &value) == nil {
			return value, true
		}
		return nil, false
	}
	kept := func(column string) bool {
		value, sent := input[column]
		if !sent {
			return true
		}
		var was any
		start, ok := stored[column]
		return ok && json.Unmarshal(start, &was) == nil && slices.Equal(optionValues(was), optionValues(value))
	}
	dependent := func(field bind.Input) bool {
		return field.Options != nil && field.Related == nil && len(field.Parents) > 0
	}
	var invalid validation.Errors
	check := func(field bind.Input, key string, chosen, parents []string) error {
		options, err := field.Options(ctx, bind.OptionsQuery{Parents: parents})
		if err != nil {
			return err
		}
		offered := func(value string) bool {
			return slices.ContainsFunc(options, func(option schema.SelectOption) bool { return option.Value == value })
		}
		if slices.ContainsFunc(chosen, func(value string) bool { return !offered(value) }) {
			message := "The selected :attribute is invalid."
			if custom, ok := field.MessagesIn(ctx)["in"]; ok {
				message = custom
			}
			invalid.Add(key, strings.ReplaceAll(message, ":attribute", field.AttributeIn(ctx)))
		}
		return nil
	}
	for _, field := range inputs {
		if !dependent(field) {
			continue
		}
		value, _ := current(field.Field.Column)
		chosen := optionValues(value)
		if len(chosen) == 0 {
			continue
		}
		parents := make([]string, len(field.Parents))
		keeps := stored != nil && kept(field.Field.Column)
		for i, parent := range field.Parents {
			if value, ok := current(parent); ok {
				parents[i] = optionText(value)
			}
			keeps = keeps && kept(parent)
		}
		if keeps {
			continue
		}
		if err := check(field, field.Field.Column, chosen, parents); err != nil {
			return err
		}
	}
	was := decoded(stored)
	held := itemFields(inputs, was, nil, "", "")
	for _, item := range itemFields(inputs, input, was, "", "") {
		chosen := optionValues(item.values[item.field.Field.Column])
		if !dependent(item.field) || len(chosen) == 0 || slices.ContainsFunc(held, item.isKeptFrom) {
			continue
		}
		parents := make([]string, len(item.field.Parents))
		for i, parent := range item.field.Parents {
			parents[i] = optionText(item.value(parent))
		}
		if err := check(item.field, item.key, chosen, parents); err != nil {
			return err
		}
	}
	if len(invalid) > 0 {
		return &web.InputError{Fields: invalid}
	}

	return nil
}

// submittedItems returns values without what an item of their lists doesn't submit, as its validation leaves it out: a
// field that an expression hides, or one of a related record that the user may not write.
func submittedItems(ctx context.Context, inputs []bind.Input, values map[string]any, operation schema.Operation) (map[string]any, error) {
	submitted := maps.Clone(values)
	for _, list := range inputs {
		items, _ := values[list.Field.Column].([]any)
		if list.Items == nil || len(items) == 0 {
			continue
		}
		var access bind.Access
		if list.Children != nil {
			var err error
			if access, err = bind.ResolveAccess(ctx, list.Children.Inputs); err != nil {
				return nil, err
			}
		}
		kept := slices.Clone(items)
		for i, item := range items {
			own, block, data := itemValues(list.Items, item)
			kind, ok := list.Items.Kind(block)
			if !ok {
				continue
			}
			own, err := submittedItems(ctx, kind.Inputs, own, operation)
			if err != nil {
				return nil, err
			}
			states, _, _ := bind.ResolveStates(kind.Inputs, own, operation, access)
			maps.DeleteFunc(own, func(column string, _ any) bool { return states.IsExcluded(column) })
			kept[i] = own
			if data {
				kept[i] = map[string]any{"type": block, "data": own}
			}
		}
		submitted[list.Field.Column] = kept
	}

	return submitted, nil
}

// An itemField is a field of an item of a repeater or a builder. Its path leaves out the positions of the items that
// hold it, which its key has, as an error's does. An item that is a related record keeps the values that it leaves out.
type itemField struct {
	field          bind.Input
	path, key      string
	values, record map[string]any
}

func (f itemField) value(column string) any {
	if value, ok := f.values[column]; ok {
		return value
	}

	return f.record[column]
}

// A reorder moves an item, so an item keeps its choice from any of the record's.
func (f itemField) isKeptFrom(stored itemField) bool {
	if stored.path != f.path {
		return false
	}

	return !slices.ContainsFunc(append([]string{f.field.Field.Column}, f.field.Parents...), func(name string) bool {
		return !slices.Equal(optionValues(stored.value(name)), optionValues(f.value(name)))
	})
}

func itemFields(inputs []bind.Input, values, stored map[string]any, path, key string) []itemField {
	var found []itemField
	for _, list := range inputs {
		if list.Items == nil {
			continue
		}
		name := list.Field.Column
		items, _ := values[name].([]any)
		for i, item := range items {
			own, block, data := itemValues(list.Items, item)
			kind, ok := list.Items.Kind(block)
			if !ok {
				continue
			}
			kindPath, itemKey := path+name+"."+block+".", key+name+"."+strconv.Itoa(i)+"."
			if data {
				itemKey += "data."
			}
			record := relatedRecord(list, own, stored)
			for _, field := range kind.Inputs {
				found = append(found, itemField{field: field, path: kindPath + field.Field.Column, key: itemKey + field.Field.Column, values: own, record: record})
			}
			found = append(found, itemFields(kind.Inputs, own, record, kindPath, itemKey)...)
		}
	}

	return found
}

func relatedRecord(list bind.Input, item, stored map[string]any) map[string]any {
	if list.Children == nil {
		return nil
	}
	records, _ := stored[list.Field.Column].([]any)
	for _, each := range records {
		record, _ := each.(map[string]any)
		if key := list.Children.KeyOf(record); key != "" && key == list.Children.KeyOf(item) {
			return record
		}
	}

	return nil
}

func decoded(stored schema.ResourceRecord) map[string]any {
	values := map[string]any{}
	for column, raw := range stored {
		var value any
		if json.Unmarshal(raw, &value) == nil {
			values[column] = value
		}
	}

	return values
}

func optionValues(value any) []string {
	list, ok := value.([]any)
	if !ok {
		list = []any{value}
	}
	var values []string
	for _, item := range list {
		if text := optionText(item); text != "" {
			values = append(values, text)
		}
	}

	return values
}

func optionText(value any) string {
	switch value := value.(type) {
	case nil:
		return ""
	case string:
		return value
	case float64:
		return strconv.FormatFloat(value, 'f', -1, 64)
	default:
		return fmt.Sprint(value)
	}
}

// Two titles may each have a tag of one name, so the rule keeps to the tenant's records.
func (r *resource) unique(ctx context.Context, field bind.Input, record any) validation.Rule {
	unique := r.model.Unique(field.Field.Column, record)
	if tenant, ok := tenantOf(ctx); ok {
		switch {
		case r.ownerField != nil:
			unique = unique.Where(r.ownerField.Column, tenant.Key)
		case r.ownedBy != nil && r.ownedBy.by == ownedByPivot:
			unique = unique.WhereGroup(func(q rows.Rows) rows.Rows { return r.tenantScope(q, tenant.Key) })
		}
	}
	if field.UniqueWhere != nil {
		unique = unique.WhereGroup(field.UniqueWhere)
	}

	return unique
}

// A value that the record holds already passes, though the user may no longer reach it.
func (r *resource) chosen(ctx context.Context, field bind.Input, record any) (validation.Rule, error) {
	if field.Related == nil || field.Exists == nil {
		return nil, nil
	}
	rule, err := chosenIn(ctx, field)
	if err != nil || record == nil {
		return rule, err
	}
	switch rule := rule.(type) {
	case chosenKeysRule:
		if attributes, err := r.editAttributes(record); err == nil {
			_ = json.Unmarshal(attributes[field.Field.Column], &rule.linked)
		}
		return rule, nil
	case chosenRule:
		rule.stored = keyText(reflect.ValueOf(record).Elem().FieldByIndex(field.Field.Index))
		if field.TreeNode != nil {
			key, err := model.RouteKey(record, r.keyColumn)
			if err != nil {
				return nil, err
			}
			rule.tree, rule.record = field.TreeNode, keyText(reflect.ValueOf(key))
		}
		return rule, nil
	}

	return rule, nil
}

type chosenRule struct {
	related *resource
	holds   func(ctx context.Context, base rows.Rows, keys []any) (bool, error)
	stored  string
	held    func() ([]string, error)
	tree    func(ctx context.Context, key any) (any, bool, error)
	record  string
}

// Validate fails with the exists rule's message on a record that the user
// may not choose.
func (c chosenRule) Validate(ctx context.Context, field validation.Field) error {
	key, ok := field.Bound()
	if !ok || c.stored != "" && fmt.Sprint(key) == c.stored {
		return nil
	}
	if c.held != nil {
		held, err := c.held()
		if err != nil || slices.Contains(held, fmt.Sprint(key)) {
			return err
		}
	}
	allowed, err := reaches(ctx, c.related, c.holds, []any{key})
	if err != nil {
		return err
	}
	if allowed && c.tree != nil {
		nested, err := nestsUnder(ctx, c.tree, key, c.record)
		if err != nil {
			return err
		}
		allowed = !nested
	}
	if !allowed {
		return &validation.Failure{Rule: "exists"}
	}

	return nil
}

// As many records as a tree select offers.
const treeLimit = 1000

// Each row up the tree is locked, so that two saves that move records at once can't close a loop between them.
func nestsUnder(ctx context.Context, node func(ctx context.Context, key any) (any, bool, error), key any, record string) (bool, error) {
	seen := map[string]bool{}
	for key != nil && len(seen) < treeLimit {
		text := keyText(reflect.ValueOf(key))
		if text == record {
			return true, nil
		}
		if text == "" || seen[text] {
			return false, nil
		}
		seen[text] = true
		parent, found, err := node(ctx, key)
		if err != nil || !found {
			return false, err
		}
		key = parent
	}

	return false, nil
}

func reaches(ctx context.Context, related *resource, holds func(ctx context.Context, base rows.Rows, keys []any) (bool, error), keys []any) (bool, error) {
	var base rows.Rows
	if related != nil {
		allowed, err := isAllowed(related.authorizeViewAny(ctx))
		if err != nil || !allowed {
			return false, err
		}
		base = related.scoped(ctx)
	}
	if holds != nil {
		return holds(ctx, base, keys)
	}

	return related.holdsAll(ctx, keys)
}

type chosenKeysRule struct {
	related *resource
	holds   func(ctx context.Context, base rows.Rows, keys []any) (bool, error)
	link    *bind.Link
	linked  []string
}

// Validate fails with the exists rule's message when a key that the record
// doesn't link yet is out of the user's reach.
func (c chosenKeysRule) Validate(ctx context.Context, field validation.Field) error {
	bound, _ := field.Bound()
	keys, _ := bound.([]string)
	var added []string
	for _, key := range keys {
		if !slices.Contains(c.linked, key) && !slices.Contains(added, key) {
			added = append(added, key)
		}
	}
	if len(added) == 0 {
		return nil
	}
	typed, err := c.link.Keys(added)
	if err != nil {
		return &validation.Failure{Rule: "exists"}
	}
	allowed, err := reaches(ctx, c.related, c.holds, typed)
	if err != nil {
		return err
	}
	if !allowed {
		return &validation.Failure{Rule: "exists"}
	}

	return nil
}

func keyText(value reflect.Value) string {
	if value.Kind() == reflect.Pointer {
		if value.IsNil() {
			return ""
		}
		value = value.Elem()
	}

	return fmt.Sprint(value.Interface())
}

func (r *resource) defaults(ctx context.Context, input map[string]any) (map[int]jsontext.Value, error) {
	defaults := map[int]jsontext.Value{}
	for i, field := range r.inputs {
		if _, sent := input[field.Field.Column]; sent {
			continue
		}
		switch {
		case field.DefaultFunc != nil:
			value, err := field.DefaultFunc(ctx)
			if err != nil {
				return nil, err
			}
			defaults[i] = value
		case field.Default != nil:
			defaults[i] = field.Default
		}
	}

	return defaults, nil
}

func (r *resource) startValues(input map[string]any, operation schema.Operation, stored schema.ResourceRecord, defaults map[int]jsontext.Value) (map[string]any, error) {
	values := maps.Clone(input)
	for i, field := range r.inputs {
		column := field.Field.Column
		if _, sent := values[column]; sent {
			continue
		}
		start := defaults[i]
		if operation != schema.OperationCreate && !field.Field.Extra {
			start = stored[column]
			if field.Format != nil {
				formatted, err := field.Format(start)
				if err != nil {
					return nil, err
				}
				start = formatted
			}
		}
		if start == nil {
			continue
		}
		var value any
		if err := json.Unmarshal(start, &value); err != nil {
			return nil, err
		}
		values[column] = value
	}

	return values, nil
}

// What the request sends for them is ignored.
func (r *resource) fillOnCreate(ctx context.Context, written *written) error {
	for _, field := range r.inputs {
		if field.FillOnCreate == nil {
			continue
		}
		value, err := field.FillOnCreate(ctx)
		if err != nil {
			return err
		}
		target := written.of(field.Field)
		filled := reflect.ValueOf(value)
		if !filled.IsValid() {
			target.SetZero()
		} else {
			target.Set(filled)
		}
		if field.Field.Extra {
			written.filled = append(written.filled, field.Field.Column)
			continue
		}
		written.inputs = append(written.inputs, field)
	}

	return nil
}

func (r *resource) apply(record any, written written) {
	target := reflect.ValueOf(record).Elem()
	for _, input := range written.inputs {
		target.FieldByIndex(input.Field.Index).Set(written.scratch.Elem().FieldByIndex(input.Field.Index))
	}
}

// A column that the record's JSON leaves out, such as a password's hash, is masked.
func (r *resource) changes(before, after any, written written) ([]FieldChange, error) {
	old := schema.ResourceRecord{}
	if before != nil {
		var err error
		if old, err = wire.Record(before); err != nil {
			return nil, err
		}
	}
	current, err := wire.Record(after)
	if err != nil {
		return nil, err
	}
	var changes []FieldChange
	for _, input := range written.inputs {
		column := input.Field.Column
		change := FieldChange{Field: column, Old: jsontext.Value("null"), New: masked}
		if value, ok := current[column]; ok {
			change.New = value
		}
		if before != nil {
			change.Old = masked
			if value, ok := old[column]; ok {
				change.Old = value
			}
			if sameJSON(change.Old, change.New) {
				continue
			}
		}
		changes = append(changes, change)
	}

	return changes, nil
}

func sameJSON(a, b jsontext.Value) bool {
	var x, y any
	if json.Unmarshal(a, &x) != nil || json.Unmarshal(b, &y) != nil {
		return false
	}

	return reflect.DeepEqual(x, y)
}

// The related records of a has-many repeater change without the record, so the edit page's version is a hash of the
// record's own and of its attributes, which hold them.
func (r *resource) formVersion(ctx context.Context, record any) (schema.RecordVersion, error) {
	version, err := r.recordVersion(ctx, record)
	if err != nil || !hasChildren(r.inputs) {
		return version, err
	}
	attributes, err := r.editAttributes(record)
	if err != nil {
		return schema.RecordVersion{}, err
	}

	return hashVersion([]any{version, attributes})
}

// A cell of the list carries its row's version, the record's own, since it writes no related record.
func (r *resource) sameVersion(req *web.Request, record any, sent string) (schema.RecordVersion, bool, error) {
	version, err := r.formVersion(req, record)
	if err != nil || version.String() == sent || !hasChildren(r.inputs) {
		return version, version.String() == sent, err
	}
	input, err := req.Bind[map[string]any]()
	if err != nil {
		return version, false, err
	}
	for _, field := range r.inputs {
		if _, writes := input[field.Field.Column]; writes && field.Children != nil {
			return version, false, nil
		}
	}
	own, err := r.recordVersion(req, record)

	return version, own.String() == sent, err
}

// The version column, or else updated_at, or else a hash of the record's attributes without its related records.
// A record is encoded only when neither its store, its version's column nor its updated_at versions it.
func (r *resource) recordVersion(_ context.Context, record any) (schema.RecordVersion, error) {
	if r.records != nil {
		if version, ok := r.storedVersion(record); ok {
			return version, nil
		}
	}
	fields := reflect.ValueOf(record).Elem()
	if r.versionField != nil {
		return schema.IntVersion(fields.FieldByIndex(r.versionField.Index).Int()), nil
	}
	if r.updatedAt != nil {
		encoded, err := json.Marshal(fields.FieldByIndex(r.updatedAt.Index).Interface())
		if err != nil {
			return schema.RecordVersion{}, err
		}
		var stamp string
		if json.Unmarshal(encoded, &stamp) == nil && stamp != "" {
			return schema.StringVersion(stamp), nil
		}
	}
	attributes, err := r.editAttributes(record)
	if err != nil {
		return schema.RecordVersion{}, err
	}
	for _, input := range r.inputs {
		if input.Children != nil {
			delete(attributes, input.Field.Column)
		}
	}

	return hashVersion(attributes)
}

func hashVersion(of any) (schema.RecordVersion, error) {
	encoded, err := json.Marshal(of, json.Deterministic(true))
	if err != nil {
		return schema.RecordVersion{}, err
	}
	hash := fnv.New64a()
	hash.Write(encoded)

	return schema.StringVersion(fmt.Sprintf("%016x", hash.Sum64())), nil
}

func sentVersion(req *web.Request) (string, bool, error) {
	input, err := req.Bind[struct {
		Version any `json:"version"`
	}]()
	if err != nil {
		return "", false, err
	}
	switch version := input.Version.(type) {
	case string:
		return version, true, nil
	case float64:
		return strconv.FormatFloat(version, 'f', -1, 64), true, nil
	case nil:
		return "", false, nil
	default:
		return fmt.Sprint(version), true, nil
	}
}

func setField(field reflect.Value, value any) error {
	v := reflect.ValueOf(value)
	target := field.Type()
	if target.Kind() == reflect.Pointer {
		target = target.Elem()
	}
	if !v.Type().ConvertibleTo(target) {
		return fmt.Errorf("a field of type %s doesn't hold the tenant's key, of type %s", field.Type(), v.Type())
	}
	converted := v.Convert(target)
	if field.Kind() == reflect.Pointer {
		pointer := reflect.New(target)
		pointer.Elem().Set(converted)
		converted = pointer
	}
	field.Set(converted)

	return nil
}

func panelOf(ctx context.Context) string {
	if panel, ok := ctx.Value(panelKey{}).(*panel); ok {
		return panel.path
	}

	return ""
}
