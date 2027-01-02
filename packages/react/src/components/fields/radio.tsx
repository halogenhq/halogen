import { descriptionId, errorId, titleId, type FieldProps, type Radio } from '@halogenhq/core';
import { toKey, type OptionsNotice } from '@halogenhq/core/choices';
import { gridColumns } from '@halogenhq/core/grid';
import { ChoiceCard } from '@/components/fields/choice-card';
import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
import { ChoiceGrid } from '@/components/fields/grid';
import { Field, FieldContent, FieldDescription, FieldError, FieldLabel, FieldSet } from '@/components/ui/field';
import { RadioGroup, RadioGroupItem } from '@/components/ui/radio-group';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

// The value is the checked option's, a boolean for a `boolean` radio, or `null`, as a select with no choice has.
export function RadioField(props: FieldProps<Radio> & { notice?: OptionsNotice | null }) {
    const { notice, component, value, onChange, onBlur, id, ariaDescribedBy, error, disabled } = props;
    const { name, required, inline, boolean, cards, columns, gridDirection } = component;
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
        const control = (
            <RadioGroupItem
                id={optionId}
                value={option.value}
                disabled={disabledOptions.includes(option.value) || undefined}
                aria-invalid={!!error}
                aria-labelledby={cards ? titleId(optionId) : undefined}
                aria-describedby={description ? descriptionId(optionId) : undefined}
                // The card has the ring.
                className={cn(cards && 'focus-visible:ring-0')}
            />
        );
        if (cards) {
            const card = { id: optionId, option, description, icon: component.icons?.[option.value], unavailable };
            return (
                <ChoiceCard key={option.value} {...card} className={cn(inline && 'has-[>[data-slot=field]]:w-auto')}>
                    {control}
                </ChoiceCard>
            );
        }
        return (
            // The field's data-disabled dims the option's label with its radio.
            <Field
                key={option.value}
                orientation="horizontal"
                className={cn('w-auto', !description && 'choice-row')}
                data-disabled={unavailable || undefined}
            >
                {control}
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
                className={cn(
                    cards && 'gap-3',
                    inline && ['flex flex-wrap', !cards && 'gap-x-6 gap-y-3'],
                    // Without options it takes no gap above the text that says why.
                    items.length === 0 && 'absolute',
                )}
            >
                {columns && !inline ? (
                    <ChoiceGrid columns={gridColumns(columns)} direction={gridDirection} className="gap-3">
                        {items}
                    </ChoiceGrid>
                ) : (
                    items
                )}
            </RadioGroup>
            {notice && <FieldDescription role={notice.role}>{notice.text}</FieldDescription>}
            <FieldHelperText component={component} id={id} value={value} />
            <FieldError id={errorId(id)}>{error}</FieldError>
        </FieldSet>
    );
}
