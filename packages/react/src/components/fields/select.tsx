import type { FormDataConvertible } from '@inertiajs/core';
import { Field, FieldDescription, FieldError, FieldLabel } from '@/components/ui/field';
import { Select as SelectRoot, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import type { FieldProps, Select } from '@/types';

export function SelectField({ component, value, error }: FieldProps<Select>) {
    const { name, label, required, placeholder, helperText } = component;
    const items = Object.entries(component.options ?? {}).map(([value, label]) => ({ value, label }));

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
                    <SelectValue placeholder={placeholder ?? undefined} />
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

export function transform(_component: Select, value: FormDataConvertible) {
    return value === '' || value === undefined ? null : value;
}
