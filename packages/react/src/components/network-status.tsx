import { toastTranslator } from '@halogenhq/core';
import { HttpNetworkError, type PendingVisit } from '@inertiajs/core';
import { router } from '@inertiajs/react';
import { WifiOffIcon } from 'lucide-react';
import { useEffect, useSyncExternalStore } from 'react';
import { useTranslator } from '@/lib/i18n';
import { preloadToasts, toast } from '@/lib/toast';

function subscribe(listener: () => void): () => void {
    window.addEventListener('online', listener);
    window.addEventListener('offline', listener);
    return () => {
        window.removeEventListener('online', listener);
        window.removeEventListener('offline', listener);
    };
}

/** Whether the browser has a network connection, as its `online` and `offline` events tell. */
export function useOnline(): boolean {
    return useSyncExternalStore(
        subscribe,
        () => navigator.onLine,
        () => true,
    );
}

/** A visit's URL as its request names it, without the hash. */
function requestUrl(url: URL | string): string {
    const parsed = new URL(url, window.location.href);
    parsed.hash = '';
    return parsed.href;
}

/**
 * The panel's network failures. While the browser is offline, a banner says so under the top bar of every page, in a
 * status region that screen readers hear. A visit that the network fails, such as a click in the sidebar, toasts with a Retry
 * button, and a write that it fails toasts that nothing was saved, since repeating a write isn't always safe; a form
 * handles its own save's failure. A background reload, such as a poll's, fails quietly under the banner, and a
 * prefetch is left to Inertia. The toasts' code loads ahead, while the network is there.
 */
export function NetworkStatus() {
    const t = useTranslator();
    const online = useOnline();

    useEffect(() => {
        preloadToasts();
        // The visits in flight by their request's URL, which a network error names.
        const visits = new Map<string, PendingVisit>();
        const stops = [
            router.on('start', ({ detail: { visit } }) => {
                if (!visit.prefetch) visits.set(requestUrl(visit.url), visit);
            }),
            router.on('finish', ({ detail: { visit } }) => {
                if (visits.get(requestUrl(visit.url)) === visit) visits.delete(requestUrl(visit.url));
            }),
            router.on('networkError', ({ detail: { error } }) => {
                const visit = error instanceof HttpNetworkError && error.url ? visits.get(error.url) : undefined;
                if (!visit) return;
                if (visit.async) return false;
                const t = toastTranslator();
                if (visit.method !== 'get') {
                    void toast({ status: 'danger', title: t('network.write_failed') });
                    return false;
                }
                void toast({
                    status: 'danger',
                    title: t('network.visit_failed'),
                    duration: 'persistent',
                    button: {
                        label: t('network.retry'),
                        onClick: () =>
                            router.visit(visit.url, {
                                only: visit.only,
                                except: visit.except,
                                preserveState: visit.preserveState,
                                preserveScroll: visit.preserveScroll,
                                replace: visit.replace,
                            }),
                    },
                });
                return false;
            }),
        ];
        return () => stops.forEach((stop) => stop());
    }, []);

    return (
        // Under the sticky top bar, by its height's token, so that it stays in view as the page scrolls.
        <div data-network-status="" role="status" className="sticky top-topbar z-sticky">
            {!online && (
                <p className="flex items-center gap-2 border-b border-warning/40 bg-warning-subtle px-page py-2 text-sm text-warning-text">
                    <WifiOffIcon aria-hidden="true" className="size-4 shrink-0" />
                    {t('network.offline')}
                </p>
            )}
        </div>
    );
}
