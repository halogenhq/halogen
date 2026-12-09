import { usePage } from '@inertiajs/react';

/**
 * The IANA time zone that the panel shows dates in, its own or the user's, whatever the browser's. Pass it to core's
 * `formatDate`, so that a host's component shows a moment as the panel's columns do.
 */
export function useTimeZone(): string {
    return usePage().props.panel.timezone;
}

/**
 * The BCP 47 locale that the page writes its numbers, amounts of money and dates in, and its number inputs read typed
 * numbers in: the page's own, or the one that the panel sets apart from its messages', whatever the browser's. Pass it
 * to core's `formatNumber` and `formatDate`, so that a host's component writes a value as the panel's columns do.
 */
export function useFormattingLocale(): string {
    return usePage().props.panel.formattingLocale;
}
