import { toKey } from '@/components/fields/select';
import {
    Field,
    FieldContent,
    FieldDescription,
    FieldError,
    FieldLabel,
    FieldLegend,
    FieldSet,
} from '@/components/ui/field';
import { RadioGroup, RadioGroupItem } from '@/components/ui/radio-group';
import { descriptionId, errorId } from '@/lib/form-store';
import { useTranslator } from '@/lib/i18n';
import type { FieldProps, Radio } from '@/types';

/**
 * Radio buttons under the field's label, stacked or, when `inline`, in a row, each with its option's description
 * under its label. The value is the checked option's, a boolean for a `boolean` radio, or `null`, as a select with
 * no choice has. A `boolean` radio without options offers `true` and `false` in the locale's words.
 */
export function RadioField(props: FieldProps<Radio>) {
    const { component, value, onChange, onBlur, id, ariaDescribedBy, error, disabled } = props;
    const { name, label, required, helperText, inline, boolean } = component;
    const t = useTranslator();
    const options =
        component.options ??
        (boolean
            ? [
                  { value: 'true', label: t('values.true') },
                  { value: 'false', label: t('values.false') },
              ]
            : []);
    const descriptions = component.descriptions ?? {};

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
                onValueChange={(next) => onChange(typeof next === 'string' ? (boolean ? next === 'true' : next) : null)}
                onBlur={onBlur}
                aria-labelledby={`${id}-legend`}
                aria-invalid={!!error}
                aria-describedby={ariaDescribedBy}
                className={inline ? 'flex flex-wrap gap-x-6 gap-y-3' : undefined}
            >
                {options.map((option, index) => {
                    const optionId = `${id}-${index}`;
                    const description = descriptions[option.value];
                    return (
                        <Field key={option.value} orientation="horizontal" className="w-auto">
                            <RadioGroupItem
                                id={optionId}
                                value={option.value}
                                aria-invalid={!!error}
                                aria-describedby={description ? descriptionId(optionId) : undefined}
                            />
                            <FieldContent>
                                <FieldLabel htmlFor={optionId} className="font-normal">
                                    {option.label}
                                </FieldLabel>
                                {description && (
                                    <FieldDescription id={descriptionId(optionId)}>{description}</FieldDescription>
                                )}
                            </FieldContent>
                        </Field>
                    );
                })}
            </RadioGroup>
            {helperText && <FieldDescription id={descriptionId(id)}>{helperText}</FieldDescription>}
            <FieldError id={errorId(id)}>{error}</FieldError>
        </FieldSet>
    );
}
