<script module lang="ts">
    import TrendingDownIcon from '@lucide/svelte/icons/trending-down';
    import TrendingUpIcon from '@lucide/svelte/icons/trending-up';

    const ICONS = { up: TrendingUpIcon, down: TrendingDownIcon, flat: null } as const;
</script>

<script lang="ts">
    import { colorClass, type StatComparison, type StatRange } from '@halogenhq/core';
    import { comparisonChange, comparisonMessage } from '@halogenhq/core/chart';
    import { cn } from '@/lib/cn';
    import { useFormattingLocale } from '@/lib/format';
    import { useTranslator } from '@/lib/i18n';
    import { TREND_COLORS } from './trend-colors';

    let { comparison, range }: { comparison: StatComparison; range?: StatRange } = $props();

    const t = useTranslator();
    const locale = useFormattingLocale();
    const change = $derived(comparisonChange(comparison, { locale: locale.current }));
    const tone = $derived(change && TREND_COLORS[change.direction]);
    const message = $derived(comparisonMessage(comparison, range));
</script>

{#if change}
    {const Trend = $derived(ICONS[change.direction])}
    <p class={cn('flex items-center gap-1', tone ? colorClass(tone, 'text') : 'text-muted-foreground')}>
        {#if Trend}
            <Trend class="size-3.5 shrink-0" aria-hidden="true" />
        {/if}
        {t(message.key, { ...message.replacements, change: change.text })}
    </p>
{/if}
