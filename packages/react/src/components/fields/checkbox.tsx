import { errorId, type Checkbox, type FieldProps } from '@halogenhq/core';
import { hasHelperText, hasHint } from '@halogenhq/core/form-control';
import { Checkbox as CheckboxControl } from '@/components/ui/checkbox';
import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
import { Field, FieldContent, FieldError } from '@/components/ui/field';
import { cn } from '@/lib/cn';

// Only an `accepted` checkbox is required in the browser: a required one may still be left unchecked, since `false` is
// a value.
export function CheckboxField(props: FieldProps<Checkbox>) {
    const { component, value, onChange, onBlur, id, ariaDescribedBy, error, disabled } = props;
    const { name, accepted } = component;

    return (
        <Field
            orientation="horizontal"
            className={cn(!hasHelperText(component) && !hasHint(component) && !error && 'choice-row')}
            data-invalid={!!error}
            data-disabled={disabled || undefined}
        >
            <CheckboxControl
                id={id}
                name={name}
                checked={value === true}
                onCheckedChange={(checked) => onChange(checked === true)}
                onBlur={onBlur}
                required={accepted}
                disabled={disabled}
                aria-invalid={!!error}
                aria-describedby={ariaDescribedBy}
            />
            <FieldContent>
                <FieldHeading component={component} id={id} />
                <FieldHelperText component={component} id={id} value={value} />
                <FieldError id={errorId(id)}>{error}</FieldError>
            </FieldContent>
        </Field>
    );
}
