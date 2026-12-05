import { Checkbox as CheckboxControl } from '@/components/ui/checkbox';
import { FieldHeading } from '@/components/fields/field-label';
import { Field, FieldContent, FieldDescription, FieldError } from '@/components/ui/field';
import { descriptionId, errorId } from '@/lib/form-store';
import type { Checkbox, FieldProps } from '@/types';

/**
 * A checkbox with its label beside it, whose value is always a boolean. Only an `accepted` checkbox is required in
 * the browser: a required one may still be left unchecked, since `false` is a value.
 */
export function CheckboxField(props: FieldProps<Checkbox>) {
    const { component, value, onChange, onBlur, id, ariaDescribedBy, error, disabled } = props;
    const { name, helperText, accepted } = component;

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
            />
            <FieldContent>
                <FieldHeading component={component} id={id} />
                {helperText && <FieldDescription id={descriptionId(id)}>{helperText}</FieldDescription>}
                <FieldError id={errorId(id)}>{error}</FieldError>
            </FieldContent>
        </Field>
    );
}
