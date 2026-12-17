import { useTranslator } from '@/lib/i18n';

// The locale that a translatable value came from where the shown content locale has none, beside the value.
export function FallbackLocale({ locale }: { locale: string }) {
    const t = useTranslator();
    const text = t('forms.locales.fallback', { locale });
    return (
        <span
            data-halogen-fallback-locale=""
            title={text}
            className="inline-flex shrink-0 rounded-sm border px-1 text-xs text-muted-foreground uppercase"
        >
            <span aria-hidden>{locale}</span>
            <span className="sr-only">{text}</span>
        </span>
    );
}
