package halogen

import (
	"context"

	"halogenhq.dev/halogen/internal/bind"
)

// reader is who reads a resource's records, which decides what of them they see.
type reader uint8

const (
	// pageReader is a page of the panel, which draws a record as its form or its infolist shows it to the viewer.
	pageReader reader = iota
	// programReader is the application's code, the HTTP API, the MCP server or the assistant, which reads values that
	// no page drew, so it leaves out what any part of the panel hides from the viewer.
	programReader
	// logReader is the activity log, which shows the changes that writes stored rather than a record. It leaves out what
	// any part of the panel hides from the viewer, and a layout's related record where they may not list its records.
	logReader
)

// readerAccess is what by sees of any record of the resource.
func (r *resource) readerAccess(ctx context.Context, by reader) (bind.Access, error) {
	if by == pageReader {
		return r.fieldAccess(ctx)
	}
	access, err := r.hidingAccess(ctx)
	if err != nil || by == programReader {
		return access, err
	}
	// The log has no related record to ask the policy about, so it asks whether the viewer lists any.
	for _, input := range r.resolved.inputs {
		if !editsRelated(input) {
			continue
		}
		related, err := childResource(ctx, input.Children)
		if err != nil {
			return bind.Access{}, err
		}
		lists, err := isAllowed(related.authorizeViewAny(ctx))
		if err != nil {
			return bind.Access{}, err
		}
		if !lists {
			access = access.Without(input.Field.Column)
		}
	}

	return access, nil
}

// accessOn is the form's access as by sees it on record, or on a create's when it is nil, which the policies of the
// related records that the form's layouts edit narrow. The log reads no record.
func (r *resource) accessOn(ctx context.Context, by reader, record any) (bind.Access, error) {
	access, err := r.readerAccess(ctx, by)
	if err != nil || by == logReader {
		return access, err
	}

	return r.onRecord(ctx, access, record)
}
