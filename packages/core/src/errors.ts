import type { HttpExceptionResponse, Page, PageProps, VisitOptions } from '@inertiajs/core';
import type { MessageKey, Translator } from './i18n';
import { keepIconNodes } from './icon-nodes';
import { isObject } from './json';
import type { ErrorProps, Flash, Notification, PageError, Panel } from './contract.gen';
import { barrierOf } from './session-ended';
import { errorBody } from './writes';

const statuses: Record<number, { title: MessageKey; description: MessageKey }> = {
    403: { title: 'errors.forbidden', description: 'errors.descriptions.forbidden' },
    404: { title: 'errors.not_found', description: 'errors.descriptions.not_found' },
    410: { title: 'errors.gone', description: 'errors.descriptions.gone' },
    419: { title: 'errors.gone', description: 'errors.expired' },
    423: { title: 'errors.locked', description: 'errors.descriptions.locked' },
    405: { title: 'errors.method_not_allowed', description: 'errors.descriptions.method_not_allowed' },
    413: { title: 'errors.content_too_large', description: 'errors.descriptions.content_too_large' },
    429: { title: 'errors.too_many_requests', description: 'errors.descriptions.too_many_requests' },
    500: { title: 'errors.server_error', description: 'errors.descriptions.server_error' },
    503: { title: 'errors.service_unavailable', description: 'errors.descriptions.service_unavailable' },
};

export function describeError(t: Translator, status: number): { title: string; description: string } {
    const { title, description } = statuses[status] ?? {
        title: 'errors.error',
        description: 'errors.descriptions.error',
    };
    return { title: t(title), description: t(description) };
}

// What a policy's bare refusal and a bare 403 say in each framework, which the catalog words for the user.
const UNAUTHORIZED = 'This action is unauthorized.';
const FORBIDDEN = 'Forbidden';

export function isUnexplained({ status, message }: PageError): boolean {
    return status === 403 && ['', UNAUTHORIZED, FORBIDDEN].includes(message);
}

// A `402` says which tenant isn't subscribed, a `403` the policy's message and a `410` what expired, each written for the
// user; any other status, and a denial without a reason of its own, says the catalog's.
export function errorDescription(t: Translator, error: PageError): string {
    const { status, message } = error;
    const explained = !!message && !isUnexplained(error);
    return [402, 403, 410].includes(status) && explained ? message : describeError(t, status).description;
}

// The errors of the fields that a request sends under `name`, by the fields' own names, as an export's options'.
/** @internal */
export function errorsUnder(errors: Record<string, string>, name: string): Record<string, string> {
    const under = Object.entries(errors).filter(([path]) => path.startsWith(`${name}.`));
    return Object.fromEntries(under.map(([path, message]) => [path.slice(name.length + 1), message]));
}

// The server answers these before the panel's page sees the request, so the page stays, with what the user entered.
const refusedBeforePanel = [405, 413, 423, 503];

type Answer = Pick<HttpExceptionResponse, 'status'> & { data: unknown };

// A firewall's refusal, or that of another server in front of the application, which answers in JSON itself.
function isBlocked({ status, data }: Answer): boolean {
    return status >= 400 && status < 500 && !isObject(errorBody(data));
}

// These mean the same whoever answers them. What the panel says of another, such as a 403, is about its own rules.
const MEANT_BY_ALL = [...refusedBeforePanel, 429];

function blockedToast(t: Translator, { status }: Answer): Notification {
    const { title, description } = MEANT_BY_ALL.includes(status)
        ? describeError(t, status)
        : { title: t('errors.blocked'), description: t('errors.descriptions.blocked', { status }) };
    return { status: 'danger', title, body: description };
}

// None when the panel leaves such failures to Inertia's error dialog.
/** @internal */
export function refusalToast(
    panel: Panel | undefined,
    t: Translator,
    response: HttpExceptionResponse,
): Notification | undefined {
    const { status } = response;
    if (!panel || panel.withoutErrorNotifications || barrierOf(response)) return undefined;
    if (!refusedBeforePanel.includes(status) && !isBlocked(response)) return undefined;
    const worded = panel.errorNotifications?.[status];
    if (worded) return { status: 'danger', title: worded.title, body: worded.body };
    return blockedToast(t, response);
}

export function refusedWriteToasts(answer: Answer, t: Translator): Notification[] {
    if (isBlocked(answer)) return [blockedToast(t, answer)];
    const { status, data } = answer;
    const page = isObject(data) ? (data as Partial<Page<ErrorProps & PageProps>>) : {};
    const flash = page.flash as Flash | undefined;
    keepIconNodes(flash);
    if (flash?.toasts?.length) return flash.toasts;
    const { title } = describeError(t, status);
    const body = errorDescription(t, { status, message: page.props?.error?.message ?? '' });
    const requestId = page.props?.requestId;
    return [{ status: 'danger', title, body, ...(requestId && { requestId }) }];
}

// What a run without a form shows of the errors that the server refused it with: each message once, with the items of a
// list that it's about, as a copy of a record may have several with the same fault.
export function errorToasts(errors: Record<string, string>, t: Translator): Notification[] {
    const items = new Map<string, string[]>();
    for (const [path, message] of Object.entries(errors)) {
        const index = /\.(\d+)\./.exec(path)?.[1];
        const item = index && t('forms.fields.repeater.item', { position: Number(index) + 1 });
        const known = items.get(message) ?? [];
        items.set(message, item && !known.includes(item) ? [...known, item] : known);
    }
    return [...items].map(([title, about]) => ({
        status: 'danger',
        title,
        ...(about.length > 0 && { body: about.join(', ') }),
    }));
}

// The `onHttpException` of a write that the page shows before the server answers: its refusal shows as a toast rather
// than as the error page. `followSession` answers what `barrierOf` tells of.
/** @internal */
export function keepPageOnRefusal(
    t: Translator,
    notify: (notification: Notification) => void,
): VisitOptions['onHttpException'] {
    return (response) => {
        if (barrierOf(response)) return;
        for (const notification of refusedWriteToasts(response, t)) notify(notification);
        return false;
    };
}
