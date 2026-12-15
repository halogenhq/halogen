package form

import (
	"context"
	"errors"
	"fmt"
	"reflect"
	"strconv"

	"go.laravel.com/numeric"
	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// Slider is a field that slides a number, or a pair of numbers from a low
// end to a high end, between a lowest and a highest value.
type Slider struct {
	field[*Slider]

	min, max float64
	step     *float64
}

// NewSlider returns a slider over the number that the column of field
// holds, a pointer to a field of the probe that the resource's form function
// receives, an integer, a float or a numeric.Decimal, from 0 to 100, or over
// the pair that a column of two numbers holds, such as a
// db.JSON[[2]float64]:
//
//	form.NewSlider(&p.ReadingTime).MinValue(1).MaxValue(60).Step(1)
func NewSlider[V any](field *V) *Slider {
	s := &Slider{max: 100}
	s.field = newField(s, field)

	return s
}

// MinValue sets the lowest value in place of 0.
func (s *Slider) MinValue(value float64) *Slider {
	s.min = value

	return s
}

// MaxValue sets the highest value in place of 100.
func (s *Slider) MaxValue(value float64) *Slider {
	s.max = value

	return s
}

// Step sets the amount each move adds or takes away.
func (s *Slider) Step(step float64) *Slider {
	s.step = &step

	return s
}

func (s *Slider) bind(probe *bind.Probe) (schema.Component, []bind.Input, error) {
	column, err := probe.Resolve(s.ptr)
	if err != nil {
		return schema.Component{}, nil, err
	}
	var problems []error
	ranged := bind.IsList(column.Type)
	t := valueType(column.Type)
	if inner, ok := bind.JSONValue(t); ok {
		t = inner
	}
	number := func(t reflect.Type) bool {
		return t.Kind() >= reflect.Int && t.Kind() <= reflect.Float64 || t == reflect.TypeFor[numeric.Decimal]()
	}
	if ranged && (t.Kind() != reflect.Array || t.Len() != 2 || !number(t.Elem())) || !ranged && !number(t) {
		problems = append(problems, fmt.Errorf("the %s slider slides a number or a pair of them, which its column, of type %s, isn't: use a number, or a db.JSON[[2]float64] for a range", column.Column, column.Type))
	}
	if s.min >= s.max {
		problems = append(problems, fmt.Errorf("the %s slider's lowest value, %v, isn't below its highest, %v", column.Column, s.min, s.max))
	}
	own := []validation.Rule{sliderBounds{min: s.min, max: s.max, ranged: ranged}}
	if !ranged {
		own = append([]validation.Rule{rule.Numeric}, own...)
	}
	resolved, err := s.resolve(probe, own...)
	if err != nil {
		problems = append(problems, err)
	}
	if err := errors.Join(problems...); err != nil {
		return schema.Component{}, nil, err
	}
	slider := &schema.Slider{FieldBase: resolved.base, MinValue: s.min, MaxValue: s.max, Step: s.step}
	setFlags(map[**bool]bool{&slider.Range: ranged, &slider.Nullable: isNullable(column.Type)})
	input := resolved.input
	input.Wire, input.Dehydrate = unwrapped(column.Type)
	component, err := schema.ComponentOf(schema.BuiltinComponent{Slider: slider})

	return component, []bind.Input{input}, err
}

// sliderBounds is the rule that a slider's value, or each end of a range,
// is within its lowest and highest values, and that a range's low end isn't
// above its high end.
type sliderBounds struct {
	min, max float64
	ranged   bool
}

// Validate fails on a value out of bounds, or on a range turned around.
func (r sliderBounds) Validate(_ context.Context, field validation.Field) error {
	value := reflect.ValueOf(field.Value)
	if value.Kind() == reflect.Pointer {
		if value.IsNil() {
			return nil
		}
		value = value.Elem()
	}
	var values []float64
	switch {
	case value.Type() == reflect.TypeFor[numeric.Decimal]():
		values = []float64{toFloat(value)}
	case r.ranged && value.Kind() == reflect.Array:
		for i := range value.Len() {
			values = append(values, toFloat(value.Index(i)))
		}
	case !r.ranged && value.IsValid() && value.CanFloat():
		values = []float64{value.Float()}
	case !r.ranged && value.IsValid() && (value.CanInt() || value.CanUint()):
		values = []float64{toFloat(value)}
	default:
		return nil
	}
	replace := map[string]string{"min": strconv.FormatFloat(r.min, 'f', -1, 64), "max": strconv.FormatFloat(r.max, 'f', -1, 64)}
	for _, v := range values {
		if v < r.min || v > r.max {
			message := "The :attribute field must be between :min and :max."
			if r.ranged {
				message = "The :attribute field must be a range within :min and :max."
			}
			return &validation.Failure{Rule: "between", Message: message, Replace: replace}
		}
	}
	if r.ranged && len(values) == 2 && values[0] > values[1] {
		return &validation.Failure{Rule: "range", Message: "The :attribute field's low end must not be above its high end."}
	}

	return nil
}

// toFloat returns a number's value as a float64.
func toFloat(value reflect.Value) float64 {
	if decimal, ok := value.Interface().(numeric.Decimal); ok {
		return decimal.Float64()
	}
	switch {
	case value.CanInt():
		return float64(value.Int())
	case value.CanUint():
		return float64(value.Uint())
	}

	return value.Float()
}
