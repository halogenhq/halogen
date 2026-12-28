/** @module @internal */

// `@halogenhq/core/password-confirmation`: asks the user to confirm it's them before the run of an action that requires
// it goes out. The server decides on every run, whatever this says.
import { HttpCancelledError, HttpResponseError, router } from '@inertiajs/core';
import type { Action, Notification, PasswordConfirmation, PasswordConfirmationStatus } from './contract.gen';
import { describeError } from './errors';
import { localeOf, type Locale, type MessageKey } from './i18n';
import { endSession } from './session-ended';
import { shownPanel, toastTranslator } from './toast';
import { errorMessage, isUnauthenticated, requestJson } from './writes';

export type ConfirmedAction = Pick<Action, 'requiresPasswordConfirmation'>;

type Notify = (notification: Notification) => void;

// What the renderer's dialog shows, which stays as the dialog closes. `panelPath` and `locale` are those of the page,
// which the dialog sits beside. The methods answer this question alone: once it's over, they do nothing.
export type AskedConfirmation = {
    // Tells the question from the one before, whose answer may still be on its way.
    id: number;
    confirmation: PasswordConfirmation;
    panelPath: string;
    locale: Locale;
    open: boolean;
    // Whether another way to confirm is on its way.
    loading: boolean;
    // The server took the user's answer, with the `status` of its response.
    accept: (status: number, notify: Notify) => void;
    // A failure other than a wrong answer, whose error the dialog shows.
    refuse: (failure: unknown, notify: Notify) => void;
    // Another of the user's ways to confirm, or the same passkey once more, which answers each challenge once.
    choose: (provider: string, notify: Notify) => Promise<void>;
    resend: (notify: Notify) => Promise<void>;
    dismiss: () => void;
};

type ConfirmOptions = {
    // Whether the trigger waits for the user. Once they confirmed it, `run` says so itself.
    onWaiting?: (waiting: boolean) => void;
    // Gives up, as the modal that asks closes. Leaving the page does too.
    signal?: AbortSignal;
};

let asked: AskedConfirmation | undefined;
let attempt: AbortController | undefined;
let questions = 0;
const listeners = new Set<() => void>();

function show(next: AskedConfirmation) {
    asked = next;
    for (const listener of listeners) listener();
}

export function subscribeToConfirmation(listener: () => void): () => void {
    listeners.add(listener);
    return () => void listeners.delete(listener);
}

export const getConfirmation = () => asked;

// Runs `run` at once, or once the user has confirmed it's them if `action` requires it. Nothing runs when the user closes
// the dialog, or while another run waits, such as after a second click.
export function confirmFirst(
    action: ConfirmedAction,
    run: () => void,
    { onWaiting = () => {}, signal }: ConfirmOptions = {},
): void {
    const panel = shownPanel();
    const url = panel?.passwordConfirmationUrl;
    // The server leads the run to the confirm page instead, as it does for a run that it refuses after this check.
    if (!action.requiresPasswordConfirmation || !url) return run();
    if (attempt || signal?.aborted) return;
    const current = (attempt = new AbortController());
    const isOver = () => attempt !== current;
    const end = (confirmed: boolean) => {
        if (isOver()) return;
        attempt = undefined;
        stop();
        current.abort();
        if (asked?.open) show({ ...asked, open: false });
        if (confirmed) run();
        else onWaiting(false);
    };
    const dismiss = () => end(false);
    const stop = router.on('navigate', dismiss);
    signal?.addEventListener('abort', dismiss, { once: true, signal: current.signal });

    const read = <T>(from: string, params?: Record<string, string>) =>
        requestJson<T>({ method: 'get', url: from, params, signal: current.signal });
    const refuse = (failure: unknown, notify: Notify) => {
        if (isOver() || failure instanceof HttpCancelledError) return;
        if (isUnauthenticated(failure)) {
            dismiss();
            endSession(failure);
            return;
        }
        const status = failure instanceof HttpResponseError ? failure.response.status : 0;
        const { title, description } = describeError(toastTranslator(), status);
        notify({ status: 'danger', title, body: errorMessage(failure) ?? description });
    };
    const accept = (status: number, notify: Notify) => {
        if (isOver()) return;
        // Anything else is no answer of the panel's, such as a proxy's page.
        if (status !== 201) return refuse(undefined, notify);
        // A page that the browser prefetched before may be the confirm page.
        router.flushAll();
        end(true);
    };
    const choose = async (provider: string, notify: Notify) => {
        if (isOver() || !asked || asked.loading) return;
        show({ ...asked, loading: true });
        try {
            const confirmation = await read<PasswordConfirmation>(url, { provider });
            if (!isOver()) show({ ...asked, confirmation, loading: false });
        } catch (failure) {
            if (isOver()) return;
            show({ ...asked, loading: false });
            refuse(failure, notify);
        }
    };
    const resend = async (notify: Notify) => {
        if (isOver() || !asked?.confirmation.resendUrl) return;
        const { resendUrl, provider } = asked.confirmation;
        try {
            await requestJson<undefined>({
                method: 'post',
                url: resendUrl,
                data: { provider },
                signal: current.signal,
            });
            if (isOver()) return;
            notify({ status: 'success', title: toastTranslator()('auth.multi_factor.challenge.code_sent') });
        } catch (failure) {
            refuse(failure, notify);
        }
    };
    const ask = async () => {
        try {
            const { confirmed } = await read<PasswordConfirmationStatus>(`${url}/status`);
            if (confirmed) return end(true);
            if (isOver()) return;
            const confirmation = await read<PasswordConfirmation>(url);
            if (isOver()) return;
            const page = { panelPath: panel.path, locale: localeOf(panel) };
            const state = { id: ++questions, confirmation, open: true, loading: false };
            show({ ...page, ...state, accept, refuse, choose, resend, dismiss });
        } catch (failure) {
            // The run goes out and the server answers it.
            if (!isUnauthenticated(failure)) return end(true);
            if (isOver()) return;
            dismiss();
            endSession(failure);
        }
    };

    onWaiting(true);
    void ask();
}

// Of each built-in second factor. A passkey needs none, and a host's provider gets the general wording.
const DESCRIPTIONS: Record<string, MessageKey | undefined> = {
    app: 'auth.multi_factor.challenge.app',
    email: 'auth.multi_factor.challenge.email',
    passkey: undefined,
};

export function challengeDescription(provider: string): MessageKey | undefined {
    return Object.hasOwn(DESCRIPTIONS, provider) ? DESCRIPTIONS[provider] : 'auth.multi_factor.challenge.code';
}

export function confirmationDescription({
    provider,
    hasPassword,
}: Pick<PasswordConfirmation, 'provider' | 'hasPassword'>): MessageKey | undefined {
    if (provider != null) return challengeDescription(provider);
    return hasPassword ? undefined : 'auth.password_confirmation.no_password';
}
