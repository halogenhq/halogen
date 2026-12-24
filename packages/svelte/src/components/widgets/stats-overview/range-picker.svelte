<script module lang="ts">
    import { lazyPart } from '@/lib/lazy';
    import { chunks } from '@/lib/page-chunks';

    const WidgetSelect = lazyPart(chunks.widgetSelect, 'WidgetSelect');
</script>

<script lang="ts">
    import type { StatRange } from '@halogenhq/core';
    import { statRangeMessage } from '@halogenhq/core/chart';
    import Suspense from '@/components/suspense.svelte';
    import { Skeleton } from '@/components/ui/skeleton';
    import type { WidgetReload } from '@/components/widgets/widget-reload';
    import { useTranslator } from '@/lib/i18n';

    let {
        ranges,
        label,
        range,
        reload,
    }: { label: string; range: StatRange; ranges: StatRange[]; reload: WidgetReload } = $props();

    const t = useTranslator();
    const items = $derived(
        ranges.map((range) => {
            const message = statRangeMessage(range);
            return { value: range, label: message ? t(message.key, message.replacements) : range };
        }),
    );
</script>

<Suspense>
    <WidgetSelect quiet label={t('widgets.stats.range', { label })} {reload} queryKey="range" value={range} {items} />
    {#snippet fallback()}
        <Skeleton class="h-7 w-28" />
    {/snippet}
</Suspense>
