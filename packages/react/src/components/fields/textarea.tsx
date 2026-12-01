import { Field, FieldDescription, FieldError, FieldLabel } from '@/components/ui/field';
import type { FieldProps } from '@/types';

export default function Textarea({
    component,
    name,
    label,
    required,
    placeholder,
    helperText,
    value,
    error,
}: FieldProps) {
    return (
        <Field data-invalid={!!error}>
            <FieldLabel htmlFor={name}>{label}</FieldLabel>
            <textarea
                id={name}
                name={name}
                required={required}
                placeholder={placeholder}
                rows={typeof component.rows === 'number' ? component.rows : 4}
                defaultValue={String(value ?? '')}
                aria-invalid={!!error}
                className="w-full min-w-0 rounded-lg border border-input bg-transparent px-2.5 py-1.5 text-base transition-colors outline-none placeholder:text-muted-foreground focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/50 disabled:cursor-not-allowed disabled:opacity-50 aria-invalid:border-destructive aria-invalid:ring-3 aria-invalid:ring-destructive/20 md:text-sm dark:bg-input/30 dark:aria-invalid:border-destructive/50 dark:aria-invalid:ring-destructive/40"
            />
            {helperText && <FieldDescription>{helperText}</FieldDescription>}
            <FieldError>{error}</FieldError>
        </Field>
    );
}
