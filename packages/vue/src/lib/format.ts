import { computed, type ComputedRef } from 'vue';
import { useLocale } from '@/lib/panel-context';

// The panel's own or the user's, whatever the browser's. Core's `formatDate` takes it, so that a host's component shows
// a moment as the panel's columns do.
export function useTimeZone(): ComputedRef<string> {
    const locale = useLocale();
    return computed(() => locale.value.timeZone);
}

// The page's own, or the one that the panel sets apart from its messages', whatever the browser's. Core's
// `formatNumber` and `formatDate` take it, so that a host's component writes a value as the panel's columns do.
export function useFormattingLocale(): ComputedRef<string> {
    const locale = useLocale();
    return computed(() => locale.value.formattingLocale);
}
