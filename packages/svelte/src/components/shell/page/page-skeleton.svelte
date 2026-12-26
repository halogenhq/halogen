<script lang="ts">
    import { navigationItems, pathOf } from '@halogenhq/core';
    import { Skeleton } from '@/components/ui/skeleton';
    import { useTranslator } from '@/lib/i18n';
    import { usePanel } from '@/lib/panel-context.svelte';

    // A page of the navigation has its title before it lands, from its item's label.
    let { url }: { url: string } = $props();
    const t = useTranslator();
    const panel = usePanel();
    const pathname = (address: string) => pathOf(address).split('?')[0];
    const title = $derived.by(() => {
        const { path, homeUrl, homeLabel, navigation = [] } = panel.current;
        const target = pathname(url);
        if (!homeUrl && target === (path || '/')) return homeLabel ?? t('pages.dashboard.title');
        return navigationItems(navigation).find((item) => pathname(item.url) === target)?.label;
    });
</script>

{#if title}<h1 class="text-[1.75rem]/8.5 font-semibold tracking-tight sm:text-3xl">{title}</h1>{/if}
<div role="status" class="flex flex-col gap-6">
    <span class="sr-only">{t('controls.pending')}</span>
    {#if !title}<Skeleton aria-hidden="true" class="h-8 w-48" />{/if}
    <Skeleton aria-hidden="true" class="h-8 w-full max-w-96" />
    <Skeleton aria-hidden="true" class="h-80 w-full" />
</div>
