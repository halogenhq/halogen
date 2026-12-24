import { formatDate } from '@halogenhq/core/formatted-date';
import { useFormattingLocale, useTimeZone } from '@/lib/format';

// Formats a day in the panel's locale and time zone.
export function useDay(): (text: string) => string {
    const locale = useFormattingLocale();
    const timeZone = useTimeZone();
    return (text) =>
        formatDate(text, { format: 'date', locale: locale.current, timeZone: timeZone.current })?.text ?? text;
}
