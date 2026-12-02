import { toKey } from '@/components/fields/select';
import { Field, FieldDescription, FieldError, FieldLabel, FieldLegend, FieldSet } from '@/components/ui/field';
import { RadioGroup, RadioGroupItem } from '@/components/ui/radio-group';
import { descriptionId, errorId } from '@/lib/form-store';
import type { FieldProps, Radio } from '@/types';

/**
 * Radio buttons under the field's label, stacked or, when `inline`, in a row. The value is the checked option's,
 * or `null`, as a select with no choice has.
 */
export function RadioField(props: FieldProps<Radio>) {
    const { component, value, onChange, onBlur, id, ariaDescribedBy, error, disabled } = props;
    const { name, label, required, helperText, inline } = component;
    const options = component.options ?? [];

    return (
        <FieldSet data-invalid={!!error}>
            <FieldLegend id={`${id}-legend`} variant="label">
                {label}
            </FieldLegend>
            <RadioGroup
                id={id}
                name={name}
                required={required}
                disabled={disabled}
                value={toKey(value)}
                onValueChange={(next) => onChange(typeof next === 'string' ? next : null)}
                onBlur={onBlur}
                aria-labelledby={`${id}-legend`}
                aria-invalid={!!error}
                aria-describedby={ariaDescribedBy}
                className={inline ? 'flex flex-wrap gap-x-6 gap-y-3' : undefined}
            >
                {options.map((option, index) => {
                    const optionId = `${id}-${index}`;
                    return (
                        <Field key={option.value} orientation="horizontal" className="w-auto">
                            <RadioGroupItem id={optionId} value={option.value} aria-invalid={!!error} />
                            <FieldLabel htmlFor={optionId} className="font-normal">
                                {option.label}
                            </FieldLabel>
                        </Field>
                    );
                })}
            </RadioGroup>
            {helperText && <FieldDescription id={descriptionId(id)}>{helperText}</FieldDescription>}
            <FieldError id={errorId(id)}>{error}</FieldError>
        </FieldSet>
    );
}
