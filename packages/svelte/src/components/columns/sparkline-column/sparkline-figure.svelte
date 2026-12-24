<script lang="ts">
    import { chartColor, formatNumber, type Color } from '@halogenhq/core';
    import { sparkline } from '@halogenhq/core/sparkline';
    import { Placeholder } from '@/components/columns/placeholder';
    import Sparkline from '@/components/patterns/sparkline.svelte';
    import { useFormattingLocale } from '@/lib/format';
    import { useTranslator } from '@/lib/i18n';

    let {
        value,
        color,
        placeholder,
        class: className,
    }: { value: unknown; color?: Color; placeholder?: string | null; class?: string } = $props();
    const t = useTranslator();
    const locale = useFormattingLocale();
    const line = $derived(sparkline(value));
    const written = (number: number) => formatNumber(number, { locale: locale.current }) ?? String(number);
</script>

{#if line}
    <Sparkline
        points={line.points}
        color={chartColor(color ?? 'primary', 0)}
        label={t('values.sparkline', {
            min: written(line.min),
            max: written(line.max),
            last: written(line.last),
        })}
        class={className}
    />
{:else}
    <Placeholder text={placeholder} />
{/if}
