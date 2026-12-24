<script lang="ts">
    import { formatNumber } from '@halogenhq/core';
    import { progressBar, type ProgressFormat } from '@halogenhq/core/progress';
    import { isBlank } from '@halogenhq/core/table';
    import { Progress, ProgressValue } from '@ui-sdk/svelte/progress';
    import { Placeholder } from '@/components/columns/placeholder';
    import { BarTrack } from '@/components/patterns/progress-bar';
    import { cn } from '@/lib/cn';
    import { useFormattingLocale } from '@/lib/format';
    import { useTranslator } from '@/lib/i18n';

    // The bar comes before its text, which keeps the bars of a list in line whatever their figures. Screen readers read
    // the text as the bar's value, so the visible one is hidden from them. The text alone takes the baseline, which keeps
    // it on the line of its row or of its label.
    let {
        format,
        value,
        max,
        label,
        placeholder,
        class: className,
    }: {
        format: ProgressFormat;
        value: unknown;
        max: unknown;
        label: string;
        placeholder?: string | null;
        // The bar's.
        class?: string;
    } = $props();
    const t = useTranslator();
    const locale = useFormattingLocale();
    const written = (number: unknown) => formatNumber(number, { locale: locale.current }) ?? String(number);
    const bar = $derived(progressBar(value, max, format));
    const text = $derived(t('values.progress', { value: written(value), max: written(max) }));
</script>

{#if isBlank(value)}
    <Placeholder text={placeholder} />
{:else if !bar}
    <span class="tabular-nums">{written(value)}</span>
{:else}
    <Progress
        value={bar.value}
        max={bar.max}
        aria-label={label}
        getValueLabel={() => text}
        class="inline-flex items-baseline gap-2"
    >
        <BarTrack color={bar.color} class={cn('shrink-0 self-center', className)} />
        <ProgressValue class="whitespace-nowrap tabular-nums">{text}</ProgressValue>
    </Progress>
{/if}
