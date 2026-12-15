package halogen

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"maps"
	"slices"
	"strings"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// A precognitive 204 has no body, so the header carries the patch.
const formStateHeader = "Halogen-Form-State"

type stepValidated struct {
	patch schema.FormStatePatch
}

func (s *stepValidated) Error() string {
	return errPrecognitionValid.Error()
}

// Is reports that a step's validation is a precognitive request's valid
// input.
func (s *stepValidated) Is(target error) bool {
	return target == errPrecognitionValid
}

// Every byte but an ASCII letter or digit is percent-encoded, since a header holds no other text safely.
func (s *stepValidated) header() (string, error) {
	encoded, err := json.Marshal(s.patch)
	if err != nil {
		return "", err
	}
	var header strings.Builder
	for _, b := range encoded {
		if 'a' <= b && b <= 'z' || 'A' <= b && b <= 'Z' || '0' <= b && b <= '9' {
			header.WriteByte(b)
			continue
		}
		fmt.Fprintf(&header, "%%%02X", b)
	}

	return header.String(), nil
}

// The hook reads only the fields that the user may see, and sets only those that they may change.
func (r *Resource[M, U]) stepValidation(ctx context.Context, operation schema.Operation, request precognition, input map[string]any) error {
	if !request.named || len(r.stepHooks) == 0 {
		return errPrecognitionValid
	}
	access, err := bind.ResolveAccess(ctx, r.inputs)
	if err != nil {
		return err
	}
	reach := reach{inputs: r.inputs, access: access, operation: operation}
	for _, hook := range r.stepHooks {
		shown := slices.DeleteFunc(slices.Clone(hook.Fields), func(column string) bool { return !reach.isShown(column) })
		if !sameFields(shown, request.only) {
			continue
		}
		values := map[string]jsontext.Value{}
		for column, value := range input {
			if !reach.isShown(column) {
				continue
			}
			encoded, err := json.Marshal(value)
			if err != nil {
				return err
			}
			values[column] = encoded
		}
		patch, err := hook.Run(ctx, operation, values)
		if err != nil {
			return err
		}
		maps.DeleteFunc(patch.State, func(name string, _ jsontext.Value) bool { return !reach.isWritable(name) })
		maps.DeleteFunc(patch.Fields, func(name string, _ schema.FieldPatch) bool { return !reach.isShown(name) })
		return &stepValidated{patch: patch}
	}

	return errPrecognitionValid
}

func sameFields(a, b []string) bool {
	a, b = slices.Clone(a), slices.Clone(b)
	slices.Sort(a)
	slices.Sort(b)

	return len(a) > 0 && slices.Equal(slices.Compact(a), slices.Compact(b))
}
