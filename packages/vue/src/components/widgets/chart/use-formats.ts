import type { Chart } from '@halogenhq/core';
import { chartFormats, type ChartFormats } from '@halogenhq/core/chart';
import { computed, type ComputedRef } from 'vue';
import { useFormattingLocale, useTimeZone } from '@/lib/format';

export function useFormats(chart: () => Chart): ComputedRef<ChartFormats> {
    const locale = useFormattingLocale();
    const timeZone = useTimeZone();
    return computed(() => chartFormats(chart(), { locale: locale.value, timeZone: timeZone.value }));
}
