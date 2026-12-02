import { cn } from 'cn';
import { FieldHeading } from '@/components/fields/field-label';
import { Field, FieldDescription, FieldError } from '@/components/ui/field';
import { Textarea as TextareaControl } from '@/components/ui/textarea';
import { descriptionId, errorId, textValue } from '@/lib/form-store';
import type { FieldProps, Textarea } from '@/types';

/** A textarea that shows `rows` lines, and with `autosize`, grows with its text from there. */
export function TextareaField(props: FieldProps<Textarea>) {
    const { component, value, onChange, onBlur, id, ariaDescribedBy, error, disabled } = props;
    const { name, required, placeholder, helperText, maxLength, minLength, autosize, readOnly } = component;
    const rows = component.rows ?? 4;

    return (
        <Field data-invalid={!!error}>
            <FieldHeading component={component} id={id} />
            <TextareaControl
                id={id}
                name={name}
                required={required}
                disabled={disabled}
                readOnly={readOnly ?? undefined}
                placeholder={placeholder ?? undefined}
                maxLength={maxLength ?? undefined}
                minLength={minLength ?? undefined}
                rows={rows}
                value={value == null ? '' : String(value)}
                onChange={(event) => onChange(textValue(component, event.target.value))}
                onBlur={onBlur}
                aria-invalid={!!error}
                aria-describedby={ariaDescribedBy}
                // `min-h` keeps the rows while the content sizes the field; a fixed field sizes by `rows`.
                style={autosize ? { minHeight: `calc(${rows}lh + 1rem + 2px)` } : undefined}
                className={cn(autosize ? 'field-sizing-content' : 'min-h-0 field-sizing-fixed')}
            />
            {helperText && <FieldDescription id={descriptionId(id)}>{helperText}</FieldDescription>}
            <FieldError id={errorId(id)}>{error}</FieldError>
        </Field>
    );
}
