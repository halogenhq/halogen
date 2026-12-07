import type { Page } from '@inertiajs/core';
import { translator, type MessageKey, type Translator } from './i18n';
import type { ErrorProps, Notification, Panel, SharedProps } from './schema.gen';

const statuses: Record<number, { title: MessageKey; description: MessageKey }> = {
    403: { title: 'errors.forbidden', description: 'errors.descriptions.forbidden' },
    404: { title: 'errors.not_found', description: 'errors.descriptions.not_found' },
    410: { title: 'errors.gone', description: 'errors.descriptions.gone' },
    405: { title: 'errors.method_not_allowed', description: 'errors.descriptions.method_not_allowed' },
    413: { title: 'errors.content_too_large', description: 'errors.descriptions.content_too_large' },
    419: { title: 'errors.page_expired', description: 'errors.descriptions.page_expired' },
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

/**
 * The statuses that the server answers before the panel sees the request, with a page of its own rather than the
 * panel's: a method the route doesn't take, a body over its limit and a request that timed out.
 */
const refusedBeforePanel = [405, 413, 503];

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

/**
 * The toasts of a write that the server refused with the panel's error page, for a page that stays where it is rather
 * than showing that page, as one that showed the write's outcome at once does: the response's own toasts, such as a
 * `429`'s, or else the error page's title with its message, the policy's for a `403`, in the response's language.
 */
export function refusedWriteToasts({ status, data }: { status: number; data: unknown }): Notification[] {
    const page = typeof data === 'object' && data !== null ? (data as Partial<Page<ErrorProps & SharedProps>>) : {};
    if (page.flash?.toasts?.length) return page.flash.toasts;
    const { title, description } = describeError(translator(page.props ?? {}), status);
    const message = page.props?.error?.message;
    const body = (status === 403 || status === 410) && message ? message : description;
    return [{ status: 'danger', title, body }];
}
