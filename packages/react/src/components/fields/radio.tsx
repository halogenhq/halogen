import { descriptionId, errorId, type FieldProps, type Radio } from '@halogenhq/core';
import { gridColumns } from '@halogenhq/core/grid';
import { fieldSurface } from '@/components/fields/control-state';
import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
import { ChoiceGrid } from '@/components/fields/grid';
import { toKey } from '@/components/fields/select';
import { Field, FieldContent, FieldDescription, FieldError, FieldLabel, FieldSet } from '@/components/ui/field';
import { RadioGroup, RadioGroupItem } from '@/components/ui/radio-group';
import { useTranslator } from '@/lib/i18n';

/**
 * Radio buttons under the field's label, stacked, in a row when `inline`, or in the field's `columns`, filled across
 * or, with the `column` direction, down, each with its option's description under its label. A disabled option shows
 * dimmed, its label with its radio, and can't be checked. The value is the checked option's, a boolean for a `boolean` radio, or `null`, as a select
 * with no choice has. A `boolean` radio without options offers `true` and `false` in the locale's words.
 */
export function RadioField(props: FieldProps<Radio>) {
    const { component, value, onChange, onBlur, id, ariaDescribedBy, error, disabled } = props;
    const { name, required, inline, boolean, columns, gridDirection } = component;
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
    const disabledOptions = component.disabledOptions ?? [];

    const items = options.map((option, index) => {
        const optionId = `${id}-${index}`;
        const description = descriptions[option.value];
        const unavailable = disabled || disabledOptions.includes(option.value);
        return (
            // The field's data-disabled dims the option's label with its radio.
            <Field
                key={option.value}
                orientation="horizontal"
                className="w-auto"
                data-disabled={unavailable || undefined}
            >
                <RadioGroupItem
                    id={optionId}
                    value={option.value}
                    disabled={disabledOptions.includes(option.value) || undefined}
                    aria-invalid={!!error}
                    aria-describedby={description ? descriptionId(optionId) : undefined}
                    className={fieldSurface}
                />
                <FieldContent>
                    <FieldLabel htmlFor={optionId} className="font-normal">
                        {option.label}
                    </FieldLabel>
                    {description && <FieldDescription id={descriptionId(optionId)}>{description}</FieldDescription>}
                </FieldContent>
            </Field>
        );
    });

    return (
        <FieldSet data-invalid={!!error}>
            <FieldHeading component={component} id={id} legendId={`${id}-legend`} />
            <RadioGroup
                id={id}
                name={name}
                required={required}
                disabled={disabled}
                value={toKey(value)}
                onValueChange={(next) => onChange(next === null ? null : boolean ? next === 'true' : next)}
                onBlur={onBlur}
                aria-labelledby={`${id}-legend`}
                aria-invalid={!!error}
                aria-describedby={ariaDescribedBy}
                className={inline ? 'flex flex-wrap gap-x-6 gap-y-3' : undefined}
            >
                {columns && !inline ? (
                    <ChoiceGrid columns={gridColumns(columns)} direction={gridDirection} className="gap-3">
                        {items}
                    </ChoiceGrid>
                ) : (
                    items
                )}
            </RadioGroup>
            <FieldHelperText component={component} id={id} value={value} />
            <FieldError id={errorId(id)}>{error}</FieldError>
        </FieldSet>
    );
}
