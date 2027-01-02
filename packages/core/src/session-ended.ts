import { router, type HttpExceptionResponse, type PendingVisit } from '@inertiajs/core';
import type { ErrorResponse, Notification } from './contract.gen';
import { isObject } from './json';
import { followMember } from './member-signal';
import { isPageVisit } from './slow-visits';
import { toastPanelPath, toastTranslator } from './toast';
import { afterWrites, errorBody, isWriting } from './writes';

// A write, and a reload that the page sends by itself, get a `401` once the session has ended. While a form on the page
// holds values that aren't saved, the page stays, and a toast leads to the login in a new tab. The login renews the
// session's cookies, so the next save goes through. Any other page goes to the login, which leads back to it, as a
// visit that the user starts does on every page.
//
// A proxy in front of the panel may refuse the same requests until the user logs in to it, or until Cloudflare has
// checked the browser. Only a page that the browser loads can show either, so a page without such a form loads anew.
const TOAST = 'session-ended';
const LOADED = 'halogen:loaded';

type Barrier = 'login' | 'challenge';

type SessionToasts = {
    // Shows the toast in place of the one with its `id`, if that still shows.
    show: (toast: Notification & { id: string }) => void;
    dismiss: (id: string) => void;
};

const unsaved = new Set<object>();
let toasts: SessionToasts | undefined;
let ended = false;
let leaving = false;
let opening: PendingVisit | undefined;
let stopFollowing: (() => void) | undefined;

// Counts a form whose values aren't saved until the function it returns runs.
export function holdUnsavedForm(): () => void {
    const form = {};
    unsaved.add(form);
    return () => void unsaved.delete(form);
}

export function hasUnsavedForm(): boolean {
    return unsaved.size > 0;
}

// What `followSession` answers, so that an `onHttpException` lets it through. Inertia's own page is the application's
// answer to a user who is logged in.
/** @internal */
export function barrierOf({ status, headers }: HttpExceptionResponse): Barrier | undefined {
    if (headers['cf-mitigated'] === 'challenge') return 'challenge';
    return status === 401 && !headers['x-inertia'] ? 'login' : undefined;
}

// The renderer follows the session before its app starts, and a second call returns the first one's stop.
/** @internal */
export function followSession(shown: SessionToasts): () => void {
    if (stopFollowing) return stopFollowing;
    toasts = shown;
    let answers = 0;
    const stops = [
        ...followMember(),
        router.on('start', ({ detail: { visit } }) => {
            if (isPageVisit(visit)) opening = visit;
        }),
        router.on('finish', ({ detail: { visit } }) => {
            if (visit.id === opening?.id) opening = undefined;
        }),
        router.on('httpException', ({ detail: { response } }) => {
            const barrier = barrierOf(response);
            if (!barrier) return;
            if (barrier === 'login' && isIdleLogout(response.data)) {
                leaveForLogin();
                return false;
            }
            if (!isWriting()) {
                tell(barrier, opening !== undefined);
                return false;
            }
            // A reload that read the session as a write replaced it gets one too, such as beside the end of an
            // impersonation. The write's own answer tells whether the user is logged in.
            const before = answers;
            void afterWrites().then(() => {
                if (answers === before) tell(barrier, true);
            });
            return false;
        }),
        router.on('success', () => {
            answers++;
            forgetLoad();
            if (!ended) return;
            ended = false;
            toasts?.dismiss(TOAST);
        }),
    ];
    const stop = () => {
        stops.forEach((each) => each());
        toasts = undefined;
        ended = leaving = false;
        opening = stopFollowing = undefined;
    };
    stopFollowing = stop;
    return stop;
}

// Answers a `401` with its failure or its body, to what the user did unless told otherwise.
export function endSession(refusal?: unknown, byUser = true): void {
    if (isIdleLogout(refusal)) leaveForLogin();
    else tell('login', byUser);
}

// Whether the panel's limit ended the login, by the `401` or its body.
export function isIdleLogout(refusal: unknown): boolean {
    const body = errorBody(refusal);
    return isObject(body) && (body as Partial<ErrorResponse>).reason === 'idle';
}

// The user may be away from the screen, so nothing of the page stays on it, and no form asks whether to leave. The
// panel's own path leads to the login page and tells the next user nothing of where the last one was.
export function leaveForLogin(): void {
    if (leaving) return;
    leaving = true;
    window.addEventListener('beforeunload', (event) => event.stopImmediatePropagation(), { capture: true });
    window.location.replace(toastPanelPath() || '/');
}

// What the user did, such as a save, shows the toast again after they dismissed it, and a poll doesn't.
function tell(barrier: Barrier, byUser: boolean): void {
    if (leaving) return;
    if (!hasUnsavedForm()) {
        const url = opening?.url.href ?? window.location.href;
        if (barrier === 'login') return askForLogin(url);
        if (load(url)) return;
    }
    showToast(barrier, byUser);
}

// The panel leads a visit to its login, so one that gets a `401` met a proxy.
function askForLogin(url: string): void {
    router.visit(url, {
        replace: opening?.replace ?? true,
        onHttpException: (response) => {
            if (!barrierOf(response)) return;
            if (hasUnsavedForm() || !load(url)) showToast('login', true);
            return false;
        },
    });
}

// Once until a visit goes through, or a proxy that refuses the panel's requests and none of the browser's would have the
// page load without end.
function load(url: string): boolean {
    try {
        if (sessionStorage.getItem(LOADED)) return false;
        sessionStorage.setItem(LOADED, 'true');
    } catch {
        return false;
    }
    leaving = true;
    // The browser may bring the page back as it left it.
    window.addEventListener('pageshow', () => void (leaving = false), { once: true });
    // An address that differs by its hash alone would only scroll.
    if (withoutHash(url) === withoutHash(window.location.href)) window.location.reload();
    else window.location.assign(url);
    return true;
}

const withoutHash = (url: string) => url.split('#', 1)[0];

function forgetLoad(): void {
    try {
        sessionStorage.removeItem(LOADED);
    } catch {
        // Nothing was kept.
    }
}

function showToast(barrier: Barrier, byUser: boolean): void {
    if (ended && !byUser) return;
    ended = true;
    const t = toastTranslator();
    const words = barrier === 'login' ? 'session_ended' : 'challenged';
    toasts?.show({
        id: TOAST,
        status: 'danger',
        title: t(`errors.${words}`),
        body: t(`errors.descriptions.${words}`),
        duration: 'persistent',
        actions: [
            {
                name: 'login',
                label: t(barrier === 'login' ? 'errors.actions.login' : 'errors.actions.open_panel'),
                url: toastPanelPath(),
                openUrlInNewTab: true,
                requiresConfirmation: false,
            },
        ],
    });
}
