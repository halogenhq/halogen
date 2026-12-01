import type { FormDataConvertible } from '@inertiajs/core';
import { Field, FieldDescription, FieldError, FieldLabel } from '@/components/ui/field';
import { Select as SelectRoot, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import type { FieldProps } from '@/types';

export default function Select({
    component,
    name,
    label,
    required,
    placeholder,
    helperText,
    value,
    error,
}: FieldProps) {
    const options = component.options && typeof component.options === 'object' ? component.options : {};
    const items = Object.entries(options).map(([value, label]) => ({ value, label: String(label) }));

    return (
        <Field data-invalid={!!error}>
            <FieldLabel htmlFor={name}>{label}</FieldLabel>
            <SelectRoot
                name={name}
                items={items}
                required={required}
                defaultValue={value === null || value === undefined ? null : String(value)}
            >
                <SelectTrigger id={name} aria-invalid={!!error} className="w-full">
                    <SelectValue placeholder={placeholder} />
                </SelectTrigger>
                <SelectContent>
                    {items.map((item) => (
                        <SelectItem key={item.value} value={item.value}>
                            {item.label}
                        </SelectItem>
                    ))}
                </SelectContent>
            </SelectRoot>
            {helperText && <FieldDescription>{helperText}</FieldDescription>}
            <FieldError>{error}</FieldError>
        </Field>
    );
}

export function transform(value: FormDataConvertible) {
    return value === '' || value === undefined ? null : value;
}
