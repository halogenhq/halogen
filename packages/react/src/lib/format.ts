import { usePage } from '@inertiajs/react';

/**
 * The IANA time zone that the panel shows dates in, its own or the user's, whatever the browser's. Pass it to core's
 * `formatDate`, so that a host's component shows a moment as the panel's columns do.
 */
export function useTimeZone(): string {
    return usePage().props.panel.timezone;
}

/** The panel's locale, which core's `formatNumber` writes every number of the panel in. */
export function useLocale(): string {
    return usePage().props.panel.locale;
}
