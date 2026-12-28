import { router } from '@inertiajs/core';
import type { Notification } from './contract.gen';
import type { Translator } from './i18n';
import { hasUnsavedForm } from './session-ended';
import { toastPanelPath, toastTranslator, type ToastButton } from './toast';
import { afterWrites, isVisiting, isWriting, yieldToWrites } from './writes';

// A tab that stays open over a deploy runs a bundle that the server may no longer have, so a part that hasn't loaded
// yet never will. Inertia tells of the server's other version: a visit of the user loads the page anew, and a request
// that the page sends by itself leaves it to the user, whom one toast and each failed part's notice tell to reload.
const TOAST = 'panel-updated';

let updated = false;
let landsElsewhere = false;
let asking = false;
let stopFollowing: (() => void) | undefined;
const listeners = new Set<() => void>();

type ShowToast = (toast: Notification & { id: string; button: ToastButton }) => void;

// The renderer follows the version before its app starts, and a second call returns the first one's stop.
/** @internal */
export function followVersion(show: ShowToast): () => void {
    if (stopFollowing) return stopFollowing;
    const tell = () => {
        if (updated) return;
        updated = true;
        listeners.forEach((listener) => listener());
        const t = toastTranslator();
        show({
            id: TOAST,
            status: 'info',
            title: t('errors.updated'),
            body: describeUpdate(t),
            duration: 'persistent',
            button: { label: t('errors.actions.reload'), onClick: () => window.location.reload() },
        });
    };
    const off = router.on('location', ({ detail: { url, versionChange } }) => {
        if (!versionChange) return;
        const staysHere = url.pathname === window.location.pathname;
        // What a write redirects to loads anew. Elsewhere, the form is saved or gone, and the browser needn't ask.
        if (isWriting()) {
            landsElsewhere = !staysHere;
            return;
        }
        // A filter's or a tab's visit would load the page anew under a form that isn't saved.
        if (isVisiting() && !(staysHere && hasUnsavedForm())) return;
        tell();
        return false;
    });
    // The smallest request that compares the versions. One that goes through means that the network failed the part,
    // which Try again loads.
    const ask = () => {
        // Inertia has no page to reload before the first one shows.
        if (updated || asking || !toastPanelPath()) return;
        asking = true;
        void afterWrites().then(() =>
            router.reload(
                yieldToWrites({ only: ['errors'], preserveErrors: true, onFinish: () => void (asking = false) }),
            ),
        );
    };
    window.addEventListener('vite:preloadError', ask);
    const stop = () => {
        off();
        window.removeEventListener('vite:preloadError', ask);
        updated = landsElsewhere = asking = false;
        stopFollowing = undefined;
    };
    stopFollowing = stop;
    return stop;
}

/** @internal */
export function isPanelUpdated(): boolean {
    return updated;
}

/** @internal */
export function subscribeToPanelUpdate(listener: () => void): () => void {
    listeners.add(listener);
    return () => listeners.delete(listener);
}

/** @internal */
export function describeUpdate(t: Translator): string {
    return t(hasUnsavedForm() ? 'errors.descriptions.updated_unsaved' : 'errors.descriptions.updated');
}

// Whether a write's redirect is loading another page of the updated panel, which leaves nothing unsaved behind.
/** @internal */
export function isLeavingForUpdate(): boolean {
    return landsElsewhere;
}
