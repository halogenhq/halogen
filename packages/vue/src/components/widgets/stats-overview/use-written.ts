import { formatNumber, type Stat } from '@halogenhq/core';
import { formatValue } from '@halogenhq/core/formatted-value';
import { useFormattingLocale, useTimeZone } from '@/lib/format';

// A moment, a size or a length of time writes as its format says. A number formats, and so does the text of an exact
// decimal under a number format, as a sum of a decimal column arrives, so that JS never rounds it; any other text, such
// as "21%", has no format.
export function useWritten() {
    const formattingLocale = useFormattingLocale();
    const timeZone = useTimeZone();
    return (stat: Stat, number: unknown) => {
        const locale = formattingLocale.value;
        if (stat.valueFormat) return formatValue(number, stat.valueFormat, { locale, timeZone: timeZone.value });
        return typeof number === 'number' || stat.numeric ? formatNumber(number, { locale, ...stat.numeric }) : null;
    };
}
