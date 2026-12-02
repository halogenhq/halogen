import { Field, FieldDescription, FieldTitle } from '@/components/ui/field';
import type { FieldProps, Placeholder } from '@/types';

const instant = /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}/;

/**
 * Read-only text under its label: the `content`, or else the record's value of the attribute the placeholder is
 * named after, with an instant in the viewer's locale and time zone. It has no input, so it submits nothing.
 */
export function PlaceholderField({ component, value }: FieldProps<Placeholder>) {
    const { name, label, helperText, content } = component;

    return (
        <Field role="group" aria-labelledby={`${name}-label`}>
            <FieldTitle id={`${name}-label`}>{label}</FieldTitle>
            <p className="text-sm break-words whitespace-pre-line text-muted-foreground">{content ?? display(value)}</p>
            {helperText && <FieldDescription>{helperText}</FieldDescription>}
        </Field>
    );
}

/** A placeholder writes nothing. */
export function transform(): undefined {
    return undefined;
}

function display(value: unknown): string {
    if (value === null || value === undefined || value === '') return '—';
    if (Array.isArray(value)) return value.length ? value.map(display).join(', ') : '—';
    if (typeof value === 'boolean') return value ? 'Yes' : 'No';
    if (typeof value === 'string' && instant.test(value)) {
        const date = new Date(value);
        if (!Number.isNaN(date.getTime())) {
            return date.toLocaleString(undefined, { dateStyle: 'medium', timeStyle: 'short' });
        }
    }
    return typeof value === 'object' ? JSON.stringify(value) : String(value);
}
