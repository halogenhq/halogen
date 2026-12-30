import { router } from '@inertiajs/core';
import type { ErrorResponse, Notification } from './contract.gen';
import { isObject } from './json';
import { followMember } from './member-signal';
import { toastPanelPath, toastTranslator } from './toast';
import { afterWrites, errorBody, isWriting } from './writes';

// A write, and a reload that the page sends by itself, get a `401` once the session has ended. While a form on the page
// holds values that aren't saved, the page stays, and a toast leads to the login in a new tab. The login renews the
// session's cookies, so the next save goes through. Any other page goes to the login, which leads back to it, as a
// visit that the user starts does on every page.
const TOAST = 'session-ended';

type SessionToasts = {
    // Shows the toast in place of the one with its `id`, if that still shows.
    show: (toast: Notification & { id: string }) => void;
    dismiss: (id: string) => void;
};

const unsaved = new Set<object>();
let toasts: SessionToasts | undefined;
let ended = false;
let leaving = false;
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

// The renderer follows the session before its app starts, and a second call returns the first one's stop.
/** @internal */
export function followSession(shown: SessionToasts): () => void {
    if (stopFollowing) return stopFollowing;
    toasts = shown;
    let answers = 0;
    const stops = [
        ...followMember(),
        router.on('httpException', ({ detail: { response } }) => {
            // Inertia's own page is the application's answer to a user who is logged in.
            if (response.status !== 401 || response.headers['x-inertia']) return;
            if (isIdleLogout(response.data)) {
                leaveForLogin();
                return false;
            }
            if (!isWriting()) {
                tellEnded(false);
                return false;
            }
            // A reload that read the session as a write replaced it gets one too, such as beside the end of an
            // impersonation. The write's own answer tells whether the user is logged in.
            const before = answers;
            void afterWrites().then(() => {
                if (answers === before) tellEnded(true);
            });
            return false;
        }),
        router.on('success', () => {
            answers++;
            if (!ended) return;
            ended = false;
            toasts?.dismiss(TOAST);
        }),
    ];
    const stop = () => {
        stops.forEach((each) => each());
        toasts = undefined;
        ended = leaving = false;
        stopFollowing = undefined;
    };
    stopFollowing = stop;
    return stop;
}

// Answers a `401` with its failure or its body, to what the user did unless told otherwise.
export function endSession(refusal?: unknown, byUser = true): void {
    if (isIdleLogout(refusal)) leaveForLogin();
    else tellEnded(byUser);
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
function tellEnded(byUser: boolean): void {
    if (!hasUnsavedForm()) {
        router.visit(window.location.href, { replace: true });
        return;
    }
    if (ended && !byUser) return;
    ended = true;
    const t = toastTranslator();
    toasts?.show({
        id: TOAST,
        status: 'danger',
        title: t('errors.session_ended'),
        body: t('errors.descriptions.session_ended'),
        duration: 'persistent',
        actions: [
            {
                name: 'login',
                label: t('errors.actions.login'),
                url: toastPanelPath(),
                openUrlInNewTab: true,
                requiresConfirmation: false,
            },
        ],
    });
}
