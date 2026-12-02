import { useTranslator } from '@/lib/i18n';

/** What a cell shows for a missing value. */
export function Placeholder() {
    const t = useTranslator();
    return (
        <span className="text-muted-foreground" aria-label={t('values.empty')}>
            —
        </span>
    );
}

export function isBlank(value: unknown) {
    return value === null || value === undefined || value === '';
}
