package form

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"reflect"
	"strings"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// FieldRef is the live value of a form's field, to build an [Expression] on
// for the VisibleWhen, HiddenWhen, RequiredWhen and DisabledWhen setters of
// another field. The value is the one the form submits: a select's options
// are text, which equals the numbers it writes, and a field that submits
// nothing, because it is hidden or disabled, reads as null.
type FieldRef struct {
	ptr any
}

// Field returns the live value of the field of ptr, a pointer to a field of
// the probe that the resource's form function receives:
//
//	form.Field(&p.Published).IsTrue()
func Field[V any](ptr *V) *FieldRef {
	return &FieldRef{ptr: ptr}
}

// Expression is a condition on a form's values, which the browser evaluates
// as the user edits the form and the panel evaluates again on the submitted
// values.
type Expression struct {
	resolve func(probe *bind.Probe) (schema.Expr, error)
}

// expression returns an expression of op over the field, which build
// completes with the field's column.
func (r *FieldRef) expression(op schema.ExprOp, check func(t reflect.Type) error, build func(expr *schema.Expr) error) *Expression {
	return &Expression{resolve: func(probe *bind.Probe) (schema.Expr, error) {
		column, err := probe.Resolve(r.ptr)
		if err != nil {
			return schema.Expr{}, err
		}
		if check != nil {
			if err := check(valueType(column.Type)); err != nil {
				return schema.Expr{}, fmt.Errorf("%s %w", column.Column, err)
			}
		}
		expr := schema.Expr{Op: op, Field: new(column.Column)}
		if build != nil {
			if err := build(&expr); err != nil {
				return schema.Expr{}, fmt.Errorf("%s: %w", column.Column, err)
			}
		}

		return expr, nil
	}}
}

// IsTrue holds while a yes or no field, of a bool column, is on.
func (r *FieldRef) IsTrue() *Expression {
	return r.expression(schema.ExprOpIsTrue, func(t reflect.Type) error {
		if t.Kind() != reflect.Bool {
			return fmt.Errorf("is of type %s, which IsTrue can't read: it reads a bool column", t)
		}
		return nil
	}, nil)
}

// Eq holds while the value equals value, as in form.Field(&p.Status).Eq("draft").
func (r *FieldRef) Eq(value any) *Expression {
	return r.expression(schema.ExprOpEq, nil, func(expr *schema.Expr) error {
		encoded, err := json.Marshal(value)
		expr.Value = encoded
		return err
	})
}

// IsIn holds while the value equals one of values. A multiple select's list
// holds when one of its items does.
func (r *FieldRef) IsIn(values ...any) *Expression {
	return r.expression(schema.ExprOpIsIn, nil, func(expr *schema.Expr) error {
		expr.Values = []jsontext.Value{}
		for _, value := range values {
			encoded, err := json.Marshal(value)
			if err != nil {
				return err
			}
			expr.Values = append(expr.Values, encoded)
		}
		return nil
	})
}

// Filled holds while the field holds a value: neither null, nor blank text,
// nor an empty list.
func (r *FieldRef) Filled() *Expression {
	return r.expression(schema.ExprOpFilled, nil, nil)
}

// Blank holds while the field holds no value, as Filled doesn't.
func (r *FieldRef) Blank() *Expression {
	return r.Filled().Not()
}

// Gt holds while the value, a number or a date, is greater than value.
func (r *FieldRef) Gt(value any) *Expression {
	return r.compare(schema.ExprOpGt, value)
}

// Gte holds while the value is greater than or equal to value.
func (r *FieldRef) Gte(value any) *Expression {
	return r.compare(schema.ExprOpGte, value)
}

// Lt holds while the value is less than value.
func (r *FieldRef) Lt(value any) *Expression {
	return r.compare(schema.ExprOpLt, value)
}

// Lte holds while the value is less than or equal to value.
func (r *FieldRef) Lte(value any) *Expression {
	return r.compare(schema.ExprOpLte, value)
}

// GtField holds while the value is greater than other's, another field of
// the form, as in form.Field(&p.Ends).GtField(form.Field(&p.Starts)).
func (r *FieldRef) GtField(other *FieldRef) *Expression {
	return r.compareField(schema.ExprOpGt, other)
}

// GteField holds while the value is greater than or equal to other's.
func (r *FieldRef) GteField(other *FieldRef) *Expression {
	return r.compareField(schema.ExprOpGte, other)
}

// LtField holds while the value is less than other's.
func (r *FieldRef) LtField(other *FieldRef) *Expression {
	return r.compareField(schema.ExprOpLt, other)
}

// LteField holds while the value is less than or equal to other's.
func (r *FieldRef) LteField(other *FieldRef) *Expression {
	return r.compareField(schema.ExprOpLte, other)
}

func (r *FieldRef) compare(op schema.ExprOp, value any) *Expression {
	return r.expression(op, nil, func(expr *schema.Expr) error {
		encoded, err := json.Marshal(value)
		expr.Than = &schema.Operand{Value: encoded}
		return err
	})
}

func (r *FieldRef) compareField(op schema.ExprOp, other *FieldRef) *Expression {
	expression := r.expression(op, nil, nil)
	resolve := expression.resolve
	expression.resolve = func(probe *bind.Probe) (schema.Expr, error) {
		expr, err := resolve(probe)
		if err != nil {
			return expr, err
		}
		column, err := probe.Resolve(other.ptr)
		if err != nil {
			return expr, err
		}
		expr.Than = &schema.Operand{Field: new(column.Column)}
		return expr, nil
	}

	return expression
}

// Contains holds while the value, text, contains text.
func (r *FieldRef) Contains(text string) *Expression {
	return r.text(schema.ExprOpContains, text)
}

// StartsWith holds while the value, text, starts with text.
func (r *FieldRef) StartsWith(text string) *Expression {
	return r.text(schema.ExprOpStartsWith, text)
}

func (r *FieldRef) text(op schema.ExprOp, text string) *Expression {
	return r.expression(op, func(t reflect.Type) error {
		if t.Kind() != reflect.String {
			return fmt.Errorf("is of type %s, which %s can't read: it reads a text column", t, op)
		}
		return nil
	}, func(expr *schema.Expr) error {
		encoded, err := json.Marshal(text)
		expr.Value = encoded
		return err
	})
}

// CountGt holds while the value, a list, has more than count items.
func (r *FieldRef) CountGt(count int) *Expression {
	return r.expression(schema.ExprOpCountGt, nil, func(expr *schema.Expr) error {
		expr.Count = new(int64(count))
		return nil
	})
}

// And holds while both expressions hold.
func (e *Expression) And(other *Expression) *Expression {
	return combine(schema.ExprOpAnd, e, other)
}

// Or holds while at least one of the expressions holds.
func (e *Expression) Or(other *Expression) *Expression {
	return combine(schema.ExprOpOr, e, other)
}

// Not holds while the expression doesn't.
func (e *Expression) Not() *Expression {
	return &Expression{resolve: func(probe *bind.Probe) (schema.Expr, error) {
		expr, err := e.resolve(probe)
		if err != nil {
			return expr, err
		}
		if expr.Op == schema.ExprOpNot && expr.Expr != nil {
			return *expr.Expr, nil
		}
		return schema.Expr{Op: schema.ExprOpNot, Expr: &expr}, nil
	}}
}

// combine returns an expression of op over a and b, whose operands of op
// join one flat list.
func combine(op schema.ExprOp, a, b *Expression) *Expression {
	return &Expression{resolve: func(probe *bind.Probe) (schema.Expr, error) {
		var operands []schema.Expr
		var problems []error
		for _, expression := range []*Expression{a, b} {
			expr, err := expression.resolve(probe)
			if err != nil {
				problems = append(problems, err)
				continue
			}
			if expr.Op == op {
				operands = append(operands, expr.Exprs...)
			} else {
				operands = append(operands, expr)
			}
		}
		return schema.Expr{Op: op, Exprs: operands}, errors.Join(problems...)
	}}
}

// derivation is where a field takes its value from while the user hasn't
// edited it: another field's value as a transform turns it, or a template of
// several fields' values.
type derivation struct {
	fields     []any
	transform  schema.DeriveTransform
	template   string
	isTemplate bool
}

// resolve returns the derivation over the probe's columns.
func (d *derivation) resolve(probe *bind.Probe) (*schema.DeriveFrom, error) {
	var columns []string
	for _, ptr := range d.fields {
		column, err := probe.Resolve(ptr)
		if err != nil {
			return nil, err
		}
		columns = append(columns, column.Column)
	}
	if len(columns) == 0 {
		return nil, errors.New("from no field: name the fields that the template's {} take")
	}
	if !d.isTemplate {
		return &schema.DeriveFrom{Field: columns[0], Using: schema.Derive{Transform: d.transform}}, nil
	}
	var filled strings.Builder
	next := 0
	for i := 0; i < len(d.template); i++ {
		c := d.template[i]
		var peek byte
		if i+1 < len(d.template) {
			peek = d.template[i+1]
		}
		switch {
		case (c == '{' && peek == '{') || (c == '}' && peek == '}'):
			filled.WriteByte(c)
			filled.WriteByte(c)
			i++
		case c == '{' && peek == '}':
			if next == len(columns) {
				return nil, errors.New("its template has more {} than fields")
			}
			filled.WriteString("{" + columns[next] + "}")
			next++
			i++
		case c == '{' || c == '}':
			return nil, fmt.Errorf("its template writes a lone %q, which {{ or }} writes", c)
		default:
			filled.WriteByte(c)
		}
	}
	if next != len(columns) {
		return nil, errors.New("its template takes a {} for each of its fields")
	}

	return &schema.DeriveFrom{Field: columns[0], Using: schema.Derive{Template: filled.String()}}, nil
}
