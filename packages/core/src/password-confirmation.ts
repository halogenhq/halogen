// `@halogenhq/core/password-confirmation`: asks the user to confirm it's them before the run of an action that requires
// it goes out. The server decides on every run, whatever this says.
import { HttpResponseError, router } from '@inertiajs/core';
import type { Action, Notification, PasswordConfirmation, PasswordConfirmationStatus } from './contract.gen';
import { describeError } from './errors';
import { localeOf, type Locale, type MessageKey } from './i18n';
import { endSession } from './session-ended';
import { shownPanel, toastTranslator } from './toast';
import { errorMessage, isUnauthenticated, requestJson } from './writes';

export type ConfirmedAction = Pick<Action, 'requiresPasswordConfirmation'>;

type Notify = (notification: Notification) => void;

// What the renderer's dialog shows, which stays as the dialog closes. `panelPath` and `locale` are those of the page,
// which the dialog sits beside.
type AskedConfirmation = {
    confirmation: PasswordConfirmation;
    panelPath: string;
    locale: Locale;
    open: boolean;
    // Whether another way to confirm is on its way.
    loading: boolean;
};

let asked: AskedConfirmation | undefined;
let answer: ((confirmed: boolean) => void) | undefined;
let isAsking = false;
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

// Runs `run` at once, or once the user has confirmed it's them if `action` requires it. The trigger shows that it is
// `waiting` meanwhile. Nothing runs when the user closes the dialog, or while another run waits, such as after a second
// click.
export function confirmFirst(
    action: ConfirmedAction,
    run: () => void,
    onWaiting: (waiting: boolean) => void = () => {},
): void {
    const panel = shownPanel();
    // The server leads the run to the confirm page instead, as it does for a run that it refuses after this check.
    if (!action.requiresPasswordConfirmation || !panel?.passwordConfirmationUrl) return run();
    if (isAsking) return;
    isAsking = true;
    onWaiting(true);
    void isConfirmed(panel.passwordConfirmationUrl, { panelPath: panel.path, locale: localeOf(panel) }).then(
        (confirmed) => {
            isAsking = false;
            onWaiting(false);
            if (confirmed) run();
        },
    );
}

async function isConfirmed(url: string, page: Pick<AskedConfirmation, 'panelPath' | 'locale'>): Promise<boolean> {
    try {
        const { confirmed } = await requestJson<PasswordConfirmationStatus>({ method: 'get', url: `${url}/status` });
        if (confirmed) return true;
        const confirmation = await requestJson<PasswordConfirmation>({ method: 'get', url });
        return await new Promise((resolve) => {
            const stop = router.on('navigate', dismissConfirmation);
            answer = (confirmed) => {
                stop();
                resolve(confirmed);
            };
            show({ ...page, confirmation, open: true, loading: false });
        });
    } catch (failure) {
        // The run goes out and the server answers it.
        if (!isUnauthenticated(failure)) return true;
        endSession();
        return false;
    }
}

function close(confirmed: boolean) {
    if (!asked?.open) return;
    show({ ...asked, open: false });
    answer?.(confirmed);
}

export function dismissConfirmation(): void {
    close(false);
}

// The server took the user's answer. A page that the browser prefetched before may be the confirm page.
export function acceptConfirmation(): void {
    router.flushAll();
    close(true);
}

// Another of the user's ways to confirm, or the same passkey once more, which answers each challenge once.
export async function chooseConfirmation(provider: string, notify: Notify): Promise<void> {
    if (!asked) return;
    const { url } = asked.confirmation;
    show({ ...asked, loading: true });
    try {
        const confirmation = await requestJson<PasswordConfirmation>({ method: 'get', url, params: { provider } });
        show({ ...asked, confirmation, loading: false });
    } catch (failure) {
        show({ ...asked, loading: false });
        refuseConfirmation(failure, notify);
    }
}

export async function resendConfirmationCode(notify: Notify): Promise<void> {
    if (!asked?.confirmation.resendUrl) return;
    const { resendUrl: url, provider } = asked.confirmation;
    try {
        await requestJson<undefined>({ method: 'post', url, data: { provider } });
        notify({ status: 'success', title: toastTranslator()('auth.multi_factor.challenge.code_sent') });
    } catch (failure) {
        refuseConfirmation(failure, notify);
    }
}

// A failure other than a wrong answer, whose error the dialog shows. The renderer tells of the network's itself.
export function refuseConfirmation(failure: unknown, notify: Notify): void {
    if (isUnauthenticated(failure)) {
        dismissConfirmation();
        endSession();
    } else if (failure instanceof HttpResponseError) {
        const { title, description } = describeError(toastTranslator(), failure.response.status);
        notify({ status: 'danger', title, body: errorMessage(failure) ?? description });
    }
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
