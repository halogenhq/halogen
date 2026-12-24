import { toastTranslator } from '@halogenhq/core';
import { HttpNetworkError, type PendingVisit } from '@inertiajs/core';
import { router } from '@inertiajs/react';
import { WifiOffIcon } from 'lucide-react';
import { memo, useEffect, useSyncExternalStore } from 'react';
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

function useOnline(): boolean {
    return useSyncExternalStore(
        subscribe,
        () => navigator.onLine,
        () => true,
    );
}

// As the visit's request names it, without the hash.
function requestUrl(url: URL | string): string {
    const parsed = new URL(url, window.location.href);
    parsed.hash = '';
    return parsed.href;
}

function isWrite({ method }: PendingVisit): boolean {
    return method !== 'get';
}

// A write that the network fails offers no Retry, since repeating one isn't always safe; a form handles its own save's
// failure. A background reload, such as a poll's, fails quietly under the banner, and a prefetch is left to Inertia.
// The toasts' code loads ahead, while the network is there.
export const NetworkStatus = memo(function NetworkStatus() {
    const t = useTranslator();
    const online = useOnline();

    useEffect(() => {
        preloadToasts();
        const visits = new Set<PendingVisit>();
        const stops = [
            router.on('start', ({ detail: { visit } }) => {
                if (!visit.prefetch) visits.add(visit);
            }),
            router.on('finish', ({ detail: { visit } }) => {
                visits.delete(visit);
            }),
            router.on('networkError', ({ detail: { error } }) => {
                // The error names its request's URL alone, which a write may share with a reload of the page.
                const url = error instanceof HttpNetworkError ? error.url : undefined;
                const failed = [...visits].filter((visit) => requestUrl(visit.url) === url);
                const visit = failed.find(isWrite) ?? failed.at(-1);
                if (!visit) return;
                const t = toastTranslator();
                // Inertia sends an optimistic write as an async visit too.
                if (isWrite(visit)) {
                    void toast({ status: 'danger', title: t('network.write_failed') });
                    return false;
                }
                if (visit.async) return false;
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
        <div data-network-status="" role="status" className="sticky top-(--header-height) z-10">
            {!online && (
                <p className="flex items-center gap-2 border-b border-warning/40 bg-warning/10 px-4 sm:px-6 xl:px-8 py-2 text-sm text-warning-text">
                    <WifiOffIcon aria-hidden="true" className="size-4 shrink-0" />
                    {t('network.offline')}
                </p>
            )}
        </div>
    );
});
