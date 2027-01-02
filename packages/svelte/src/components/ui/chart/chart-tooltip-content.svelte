<script lang="ts">
    import { getChartContext } from 'layerchart';
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { cn } from '@/lib/cn';
    import { useChart } from './context';

    let {
        class: className,
        indicator = 'dot',
        hideLabel = false,
        hideIndicator = false,
        labelKey,
        labelFormatter,
        labelClassName,
        formatter,
        color,
        ...props
    }: Omit<SvelteHTMLElements['div'], 'children'> & {
        hideLabel?: boolean;
        hideIndicator?: boolean;
        indicator?: 'line' | 'dot' | 'dashed';
        labelKey?: string;
        labelFormatter?: (value: unknown) => string;
        labelClassName?: string;
        formatter?: (value: unknown, key: string) => string;
        color?: string;
    } = $props();

    const chart = useChart();
    const context = getChartContext();

    const items = $derived(context.tooltip.series.filter((item) => item.value !== undefined));
    const nestLabel = $derived(items.length === 1 && indicator !== 'dot');
    const label = $derived.by(() => {
        const datum = context.tooltip.data;
        if (hideLabel || datum == null) {
            return undefined;
        }
        const value = labelKey ? (chart.config[labelKey]?.label ?? datum[labelKey]) : context.x(datum);
        return labelFormatter ? labelFormatter(value) : value;
    });

    const formatted = (value: unknown, key: string) =>
        formatter?.(value, key) ?? (typeof value === 'number' ? value.toLocaleString() : String(value));
</script>

{#snippet heading()}
    {#if label !== undefined}<div class={cn('font-medium', labelClassName)}>{label}</div>{/if}
{/snippet}

{#if items.length > 0}
    <div
        class={cn(
            'grid min-w-32 items-start gap-1.5 rounded-lg border border-border/50 bg-background px-2.5 py-1.5 text-xs shadow-xl',
            className,
        )}
        {...props}
    >
        {#if !nestLabel}{@render heading()}{/if}
        <div class="grid gap-1.5">
            {#each items as item (item.key)}
                {const config = $derived(chart.config[item.key])}
                {const shade = $derived(color ?? item.color ?? `var(--color-${item.key})`)}
                <div
                    class={cn(
                        'flex w-full flex-wrap items-stretch gap-2 [&>svg]:h-2.5 [&>svg]:w-2.5 [&>svg]:text-muted-foreground',
                        indicator === 'dot' && 'items-center',
                    )}
                >
                    {#if config?.icon}
                        <config.icon />
                    {:else if !hideIndicator}
                        <div
                            class={cn('shrink-0 rounded-[2px] border-(--color-border) bg-(--color-bg)', {
                                'h-2.5 w-2.5': indicator === 'dot',
                                'w-1': indicator === 'line',
                                'w-0 border-[1.5px] border-dashed bg-transparent': indicator === 'dashed',
                                'my-0.5': nestLabel && indicator === 'dashed',
                            })}
                            style="--color-bg: {shade}; --color-border: {shade}"
                        ></div>
                    {/if}
                    <div
                        class={cn('flex flex-1 justify-between leading-none', nestLabel ? 'items-end' : 'items-center')}
                    >
                        <div class="grid gap-1.5">
                            {#if nestLabel}{@render heading()}{/if}
                            <span class="text-muted-foreground">{config?.label ?? item.label}</span>
                        </div>
                        {#if item.value != null}
                            <span class="font-mono font-medium text-foreground tabular-nums">
                                {formatted(item.value, item.key)}
                            </span>
                        {/if}
                    </div>
                </div>
            {/each}
        </div>
    </div>
{/if}
