import type { MessageKey, Translator } from './i18n';
import type { Notification, Panel } from './schema.gen';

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
