import { Field, FieldDescription, FieldTitle } from '@/components/ui/field';
import { useTranslator, type Translator } from '@/lib/i18n';
import type { TextEntry } from '@/types';

const instant = /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}/;

/**
 * Read-only text under its label: the entry's value in the record, with an instant in the viewer's locale and time
 * zone, or its `placeholder` when it has none, as on the create page. It has no input and no value in the form store.
 */
export function TextEntryView({ component, value }: { component: TextEntry; value: unknown }) {
    const { name, label, helperText, placeholder } = component;
    const text = display(value, useTranslator());

    return (
        <Field role="group" aria-labelledby={`${name}-label`}>
            <FieldTitle id={`${name}-label`}>{label}</FieldTitle>
            <p className="text-sm break-words whitespace-pre-line text-muted-foreground">
                {text ?? placeholder ?? '—'}
            </p>
            {helperText && <FieldDescription>{helperText}</FieldDescription>}
        </Field>
    );
}

/** The text of `value`, or `undefined` when it has none. */
function display(value: unknown, t: Translator): string | undefined {
    if (value === null || value === undefined || value === '') return undefined;
    if (Array.isArray(value)) {
        return value.length ? value.map((item) => display(item, t) ?? '—').join(', ') : undefined;
    }
    if (typeof value === 'boolean') return t(value ? 'values.true' : 'values.false');
    if (typeof value === 'string' && instant.test(value)) {
        const date = new Date(value);
        if (!Number.isNaN(date.getTime())) {
            return date.toLocaleString(undefined, { dateStyle: 'medium', timeStyle: 'short' });
        }
    }
    return typeof value === 'object' ? JSON.stringify(value) : String(value);
}
