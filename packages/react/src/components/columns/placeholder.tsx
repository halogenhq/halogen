import { useTranslator } from '@/lib/i18n';

/** What a cell shows for a missing value: its column's `text`, or a dash. */
export function Placeholder({ text }: { text?: string | null }) {
    const t = useTranslator();
    if (text) return <span className="text-muted-foreground">{text}</span>;
    return (
        <span className="text-muted-foreground" aria-label={t('values.empty')}>
            —
        </span>
    );
}

export function isBlank(value: unknown) {
    return value === null || value === undefined || value === '';
}
