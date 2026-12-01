import type { FormDataConvertible } from '@inertiajs/core';
import { Field, FieldDescription, FieldError, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import type { FieldProps, TextInput } from '@/types';

export function TextInputField({ component, value, error }: FieldProps<TextInput>) {
    const { name, label, required, placeholder, helperText, maxLength, minLength, pattern, inputMode } = component;
    const password = component.type === 'password';

    return (
        <Field data-invalid={!!error}>
            <FieldLabel htmlFor={name}>{label}</FieldLabel>
            <Input
                id={name}
                name={name}
                type={component.type ?? 'text'}
                required={required}
                placeholder={placeholder ?? undefined}
                maxLength={maxLength ?? undefined}
                minLength={minLength ?? undefined}
                pattern={pattern ?? undefined}
                inputMode={inputMode ?? undefined}
                defaultValue={password ? undefined : String(value ?? '')}
                autoComplete={password ? 'new-password' : undefined}
                aria-invalid={!!error}
            />
            {helperText && <FieldDescription>{helperText}</FieldDescription>}
            <FieldError>{error}</FieldError>
        </Field>
    );
}

/** An empty input of a nullable column sends `null`, so that clearing it stores no value. */
export function transform(component: TextInput, value: FormDataConvertible) {
    return component.nullable && value === '' ? null : value;
}
