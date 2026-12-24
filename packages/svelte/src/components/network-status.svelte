<script module lang="ts">
    import type { PendingVisit } from '@inertiajs/core';

    // As the visit's request names it, without the hash.
    function requestUrl(url: URL | string): string {
        const parsed = new URL(url, window.location.href);
        parsed.hash = '';
        return parsed.href;
    }

    function isWrite({ method }: PendingVisit): boolean {
        return method !== 'get';
    }
</script>

<script lang="ts">
    import { toastTranslator } from '@halogenhq/core';
    import { HttpNetworkError } from '@inertiajs/core';
    import { router } from '@inertiajs/svelte';
    import WifiOffIcon from '@lucide/svelte/icons/wifi-off';
    import { onMount } from 'svelte';
    import { online } from 'svelte/reactivity/window';
    import { useTranslator } from '@/lib/i18n';
    import { preloadToasts, toast } from '@/lib/toast';
    import { useIsHydrated } from '@/lib/use-hydrated.svelte';

    // A write that the network fails offers no Retry, since repeating one isn't always safe; a form handles its own
    // save's failure. A background reload, such as a poll's, fails quietly under the banner, and a prefetch is left to
    // Inertia. The toasts' code loads ahead, while the network is there.
    const t = useTranslator();
    const hydrated = useIsHydrated();
    const isOffline = $derived(hydrated.current && online.current === false);

    onMount(() => {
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
    });
</script>

<!-- Under the sticky top bar, by its height's token, so that it stays in view as the page scrolls. -->
<div data-network-status="" role="status" class="sticky top-(--header-height) z-10">
    {#if isOffline}
        <p
            class="flex items-center gap-2 border-b border-warning/40 bg-warning/10 px-4 sm:px-6 xl:px-8 py-2 text-sm text-warning-text"
        >
            <WifiOffIcon aria-hidden="true" class="size-4 shrink-0" />
            {t('network.offline')}
        </p>
    {/if}
</div>
