import type { Chart } from '@halogenhq/core';
import { chartFormats, type ChartFormats } from '@halogenhq/core/chart';
import { useFormattingLocale, useTimeZone } from '@/lib/format';
import type { Current } from '@/lib/use-snapshot.svelte';

export function useFormats(chart: () => Chart): Current<ChartFormats> {
    const locale = useFormattingLocale();
    const timeZone = useTimeZone();
    const formats = $derived(chartFormats(chart(), { locale: locale.current, timeZone: timeZone.current }));
    return {
        get current() {
            return formats;
        },
    };
}
