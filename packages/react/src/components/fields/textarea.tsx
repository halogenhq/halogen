import type { FormDataConvertible } from '@inertiajs/core';
import { cn } from 'cn';
import { Field, FieldDescription, FieldError, FieldLabel } from '@/components/ui/field';
import { Textarea as TextareaControl } from '@/components/ui/textarea';
import type { FieldProps, Textarea } from '@/types';

/** A textarea that shows `rows` lines, and with `autosize`, grows with its text from there. */
export function TextareaField({ component, value, error }: FieldProps<Textarea>) {
    const { name, label, required, placeholder, helperText, maxLength, minLength, autosize } = component;
    const rows = component.rows ?? 4;

    return (
        <Field data-invalid={!!error}>
            <FieldLabel htmlFor={name}>{label}</FieldLabel>
            <TextareaControl
                id={name}
                name={name}
                required={required}
                placeholder={placeholder ?? undefined}
                maxLength={maxLength ?? undefined}
                minLength={minLength ?? undefined}
                rows={rows}
                defaultValue={String(value ?? '')}
                aria-invalid={!!error}
                // `min-h` keeps the rows while the content sizes the field; a fixed field sizes by `rows`.
                style={autosize ? { minHeight: `calc(${rows}lh + 1rem + 2px)` } : undefined}
                className={cn(autosize ? 'field-sizing-content' : 'min-h-0 field-sizing-fixed')}
            />
            {helperText && <FieldDescription>{helperText}</FieldDescription>}
            <FieldError>{error}</FieldError>
        </Field>
    );
}

/** An empty input of a nullable column sends `null`, so that clearing it stores no value. */
export function transform(component: Textarea, value: FormDataConvertible) {
    return component.nullable && value === '' ? null : value;
}
