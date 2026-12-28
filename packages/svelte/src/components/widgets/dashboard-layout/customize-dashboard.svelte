<script module lang="ts">
    import { lazyPart } from '@/lib/lazy';
    import { chunks } from '@/lib/page-chunks';

    const LayoutTools = lazyPart(chunks.layoutTools, 'LayoutTools');
</script>

<script lang="ts">
    import type { Dashboard } from '@halogenhq/core';
    import { customizeDashboard } from '@halogenhq/core/dashboard-layout';
    import CheckIcon from '@lucide/svelte/icons/check';
    import LayoutDashboardIcon from '@lucide/svelte/icons/layout-dashboard';
    import { Button } from '@/components/patterns/button';
    import { useIsInActionsBar, useIsPageHeader } from '@/components/patterns/page-header';
    import Suspense from '@/components/suspense.svelte';
    import { useTranslator } from '@/lib/i18n';
    import { useIsCustomizing } from '@/lib/use-customizing.svelte';

    // One button starts and ends it, so that it keeps the focus. The code of what it shows starts loading as the pointer
    // or the focus reaches it.
    let { dashboard }: { dashboard: Dashboard } = $props();
    const t = useTranslator();
    const customizing = useIsCustomizing(() => dashboard.url);
    const size = useIsPageHeader() ? 'lg' : 'default';
    // The bar would hold nothing else on most dashboards, and only what goes on needs to be at hand.
    const isInBar = useIsInActionsBar();
    const load = () => {
        void chunks.layoutTools();
        void chunks.customizedWidgets();
    };
</script>

{#if customizing.current || !isInBar}
    <div class="flex items-center gap-2 print:hidden" data-customizing={customizing.current ? '' : undefined}>
        {#if customizing.current}
            <Suspense><LayoutTools {dashboard} {size} /></Suspense>
        {/if}
        <!-- The icon alone beside a phone's title. -->
        <Button
            class="max-sm:aspect-square max-sm:px-0"
            variant={customizing.current ? 'default' : 'outline'}
            {size}
            data-customize-dashboard=""
            onpointerenter={load}
            onfocus={load}
            onclick={() => customizeDashboard(customizing.current ? undefined : dashboard.url)}
        >
            {#if customizing.current}
                <CheckIcon aria-hidden="true" />
            {:else}
                <LayoutDashboardIcon aria-hidden="true" />
            {/if}
            <span class="max-sm:sr-only">{t(customizing.current ? 'actions.done' : 'widgets.layout.customize')}</span>
        </Button>
    </div>
{/if}
