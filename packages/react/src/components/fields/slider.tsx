import { errorId, type FieldProps, type Slider } from '@halogenhq/core';
import { SliderValue } from '@ui-sdk/react/slider';
import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
import { Field, FieldError } from '@/components/ui/field';
import { Slider as SliderControl } from '@/components/ui/slider';
import { useTranslator } from '@/lib/i18n';

/**
 * A number between `minValue` and `maxValue` that a thumb moves by `step`, or with `range`, a pair from a low end to a
 * high end, each with a thumb of its own, which it writes as an array. The value shows beside the label. A nullable
 * column's empty value shows the thumbs at the ends until one moves.
 */
export function SliderField(props: FieldProps<Slider>) {
    const { component, value, onChange, onBlur, id, ariaDescribedBy, error, disabled } = props;
    const { label, minValue, maxValue, step, range } = component;
    const t = useTranslator();
    const shown = range
        ? Array.isArray(value) && value.length === 2
            ? value.map(Number)
            : [minValue, maxValue]
        : typeof value === 'number'
          ? value
          : minValue;
    const thumbs = range
        ? [t('forms.fields.slider.low', { label }), t('forms.fields.slider.high', { label })]
        : [label];

    return (
        <Field data-invalid={!!error}>
            <SliderControl
                id={id}
                thumbs={thumbs}
                value={shown}
                onValueChange={(next) => onChange(next)}
                onValueCommit={() => onBlur?.()}
                min={minValue}
                max={maxValue}
                step={step ?? undefined}
                required={component.required}
                disabled={disabled}
                readOnly={component.readOnly ?? undefined}
                aria-describedby={ariaDescribedBy}
                aria-invalid={!!error}
                className="flex flex-col gap-3"
            >
                <div className="flex items-center justify-between gap-2">
                    <FieldHeading component={component} id={id} />
                    <SliderValue className="text-sm text-muted-foreground tabular-nums" />
                </div>
            </SliderControl>
            <FieldHelperText component={component} id={id} value={value} />
            <FieldError id={errorId(id)}>{error}</FieldError>
        </Field>
    );
}
