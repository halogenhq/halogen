import { useLocale } from '@/lib/panel-context.svelte';
import type { Current } from '@/lib/use-snapshot.svelte';

// The panel's own or the user's, whatever the browser's. Core's `formatDate` takes it, so that a host's component shows
// a moment as the panel's columns do.
export function useTimeZone(): Current<string> {
    const locale = useLocale();
    return {
        get current() {
            return locale.current.timeZone;
        },
    };
}

// The page's own, or the one that the panel sets apart from its messages', whatever the browser's. Core's
// `formatNumber` and `formatDate` take it, so that a host's component writes a value as the panel's columns do.
export function useFormattingLocale(): Current<string> {
    const locale = useLocale();
    return {
        get current() {
            return locale.current.formattingLocale;
        },
    };
}
