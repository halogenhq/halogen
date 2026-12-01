import type { FormDataConvertible } from '@inertiajs/core';
import { Field, FieldDescription, FieldError, FieldLabel } from '@/components/ui/field';
import type { FieldProps, Textarea } from '@/types';

export function TextareaField({ component, value, error }: FieldProps<Textarea>) {
    const { name, label, required, placeholder, helperText, maxLength, minLength } = component;

    return (
        <Field data-invalid={!!error}>
            <FieldLabel htmlFor={name}>{label}</FieldLabel>
            <textarea
                id={name}
                name={name}
                required={required}
                placeholder={placeholder ?? undefined}
                maxLength={maxLength ?? undefined}
                minLength={minLength ?? undefined}
                rows={4}
                defaultValue={String(value ?? '')}
                aria-invalid={!!error}
                className="w-full min-w-0 rounded-lg border border-input bg-transparent px-2.5 py-1.5 text-base transition-colors outline-none placeholder:text-muted-foreground focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/50 disabled:cursor-not-allowed disabled:opacity-50 aria-invalid:border-destructive aria-invalid:ring-3 aria-invalid:ring-destructive/20 md:text-sm dark:bg-input/30 dark:aria-invalid:border-destructive/50 dark:aria-invalid:ring-destructive/40"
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
