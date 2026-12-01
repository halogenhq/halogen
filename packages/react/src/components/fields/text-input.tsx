import { Field, FieldDescription, FieldError, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import type { FieldProps } from '@/types';

const types = ['text', 'email', 'password', 'tel', 'url'];

export default function TextInput({
    component,
    name,
    label,
    required,
    placeholder,
    helperText,
    value,
    error,
}: FieldProps) {
    const type = typeof component.type === 'string' && types.includes(component.type) ? component.type : 'text';
    const password = type === 'password';

    return (
        <Field data-invalid={!!error}>
            <FieldLabel htmlFor={name}>{label}</FieldLabel>
            <Input
                id={name}
                name={name}
                type={type}
                required={required}
                placeholder={placeholder}
                maxLength={typeof component.maxLength === 'number' ? component.maxLength : undefined}
                defaultValue={password ? undefined : String(value ?? '')}
                autoComplete={password ? 'new-password' : undefined}
                aria-invalid={!!error}
            />
            {helperText && <FieldDescription>{helperText}</FieldDescription>}
            <FieldError>{error}</FieldError>
        </Field>
    );
}
