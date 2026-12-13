import { errorId, type Checkbox, type FieldProps } from '@halogenhq/core';
import { fieldSurface } from '@/components/fields/control-state';
import { Checkbox as CheckboxControl } from '@/components/ui/checkbox';
import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
import { Field, FieldContent, FieldError } from '@/components/ui/field';

/**
 * A checkbox with its label beside it, whose value is always a boolean. Only an `accepted` checkbox is required in
 * the browser: a required one may still be left unchecked, since `false` is a value.
 */
export function CheckboxField(props: FieldProps<Checkbox>) {
    const { component, value, onChange, onBlur, id, ariaDescribedBy, error, disabled } = props;
    const { name, accepted } = component;

    return (
        <Field orientation="horizontal" data-invalid={!!error}>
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
                className={fieldSurface}
            />
            <FieldContent>
                <FieldHeading component={component} id={id} />
                <FieldHelperText component={component} id={id} value={value} />
                <FieldError id={errorId(id)}>{error}</FieldError>
            </FieldContent>
        </Field>
    );
}
