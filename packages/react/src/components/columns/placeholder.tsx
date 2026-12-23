import { isBlankText } from '@halogenhq/core';
import { Skeleton } from '@/components/ui/skeleton';
import { useTranslator } from '@/lib/i18n';

export function Placeholder({ text }: { text?: string | null }) {
    const t = useTranslator();
    if (text) return <span className="text-muted-foreground">{text}</span>;
    return (
        <span className="text-muted-foreground">
            <span aria-hidden="true">—</span>
            <span className="sr-only">{t('values.empty')}</span>
        </span>
    );
}

// Holds the place of a lazy column's value, which arrives after the row once the table shows.
export function LazyPlaceholder({ label }: { label: string }) {
    const t = useTranslator();
    return (
        <span className="inline-flex">
            <Skeleton aria-hidden className="h-4 w-16" />
            <span className="sr-only">{t('table.lazy_value', { label })}</span>
        </span>
    );
}

export function isBlank(value: unknown) {
    return (
        value === null ||
        value === undefined ||
        (typeof value === 'string' && isBlankText(value)) ||
        (Array.isArray(value) && value.length === 0)
    );
}
