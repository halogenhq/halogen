import type { CSSProperties } from 'react';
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

// Holds the place of a lazy column's value, which arrives after the row once the table shows. `box` is the value's own
// size where the column knows it.
export function LazyPlaceholder({ label, box }: { label: string; box?: CSSProperties }) {
    const t = useTranslator();
    return (
        <span className="inline-flex align-middle">
            <Skeleton aria-hidden className="h-4 w-16" style={box} />
            <span className="sr-only">{t('table.lazy_value', { label })}</span>
        </span>
    );
}
