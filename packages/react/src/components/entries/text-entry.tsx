import { useTranslator, type Translator } from '@/lib/i18n';
import type { TextEntry } from '@/types';

const instant = /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}/;

/**
 * The entry's value as text, with an instant in the viewer's locale and time zone, or its `placeholder` when it has
 * none, as on the create page.
 */
export function TextEntryContent({ component, value }: { component: TextEntry; value: unknown }) {
    const text = display(value, useTranslator());
    return (
        <p className="text-sm break-words whitespace-pre-line text-muted-foreground">
            {text ?? component.placeholder ?? '—'}
        </p>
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
