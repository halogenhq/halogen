import type { Page, PageProps } from '@inertiajs/core';
import { translator, type MessageKey, type Translator } from './i18n';
import type { ErrorProps, Notification, PageError, Panel } from './contract.gen';

const statuses: Record<number, { title: MessageKey; description: MessageKey }> = {
    403: { title: 'errors.forbidden', description: 'errors.descriptions.forbidden' },
    404: { title: 'errors.not_found', description: 'errors.descriptions.not_found' },
    410: { title: 'errors.gone', description: 'errors.descriptions.gone' },
    423: { title: 'errors.locked', description: 'errors.descriptions.locked' },
    405: { title: 'errors.method_not_allowed', description: 'errors.descriptions.method_not_allowed' },
    413: { title: 'errors.content_too_large', description: 'errors.descriptions.content_too_large' },
    429: { title: 'errors.too_many_requests', description: 'errors.descriptions.too_many_requests' },
    500: { title: 'errors.server_error', description: 'errors.descriptions.server_error' },
    503: { title: 'errors.service_unavailable', description: 'errors.descriptions.service_unavailable' },
};

/** The heading and the human message of an error's status. */
export function describeError(t: Translator, status: number): { title: string; description: string } {
    const { title, description } = statuses[status] ?? {
        title: 'errors.error',
        description: 'errors.descriptions.error',
    };
    return { title: t(title), description: t(description) };
}

// A `403` says the policy's message and a `410` what expired, each written for the user; any other status says its own.
export function errorDescription(t: Translator, { status, message }: PageError): string {
    return (status === 403 || status === 410) && message ? message : describeError(t, status).description;
}

/**
 * The statuses that the server answers before the panel's page sees the request, with a page of its own or none: a
 * method the route doesn't take, a body over its limit, a request that waited too long for another of its session,
 * and one that timed out or came while the application is down for maintenance. The page stays, with what the user
 * entered.
 */
const refusedBeforePanel = [405, 413, 423, 503];

/**
 * The toast of a visit that the server refused before the panel saw it, in the panel's wording of its status or else
 * Halogen's, or none when the panel leaves such failures to Inertia's error dialog.
 */
export function refusalToast(panel: Panel | undefined, t: Translator, status: number): Notification | undefined {
    if (!panel || panel.withoutErrorNotifications || !refusedBeforePanel.includes(status)) return undefined;
    const worded = panel.errorNotifications?.[status];
    if (worded) return { status: 'danger', title: worded.title, body: worded.body };
    const { title, description } = describeError(t, status);
    return { status: 'danger', title, body: description };
}

// Inertia omits the once catalog when the page already holds it.
export function refusedWriteToasts({ status, data }: { status: number; data: unknown }, t: Translator): Notification[] {
    const page = typeof data === 'object' && data !== null ? (data as Partial<Page<ErrorProps & PageProps>>) : {};
    if (page.flash?.toasts?.length) return page.flash.toasts;
    const words = page.props?.translations ? translator(page.props) : t;
    const { title } = describeError(words, status);
    const body = errorDescription(words, { status, message: page.props?.error?.message ?? '' });
    return [{ status: 'danger', title, body }];
}
