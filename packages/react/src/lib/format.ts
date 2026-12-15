import { usePage } from '@inertiajs/react';

// The panel's own or the user's, whatever the browser's. Core's `formatDate` takes it, so that a host's component shows
// a moment as the panel's columns do.
export function useTimeZone(): string {
    return usePage().props.panel.timezone;
}

// The page's own, or the one that the panel sets apart from its messages', whatever the browser's. Core's
// `formatNumber` and `formatDate` take it, so that a host's component writes a value as the panel's columns do.
export function useFormattingLocale(): string {
    return usePage().props.panel.formattingLocale;
}
