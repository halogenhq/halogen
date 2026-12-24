<script lang="ts">
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { cn } from '@/lib/cn';
    import { useChart } from './context';

    let {
        class: className,
        hideIcon = false,
        verticalAlign = 'bottom',
        ...props
    }: Omit<SvelteHTMLElements['div'], 'children'> & {
        hideIcon?: boolean;
        verticalAlign?: 'top' | 'bottom';
    } = $props();

    const chart = useChart();
</script>

<div
    class={cn('flex items-center justify-center gap-4', verticalAlign === 'top' ? 'pb-3' : 'pt-3', className)}
    {...props}
>
    {#each Object.entries(chart.config) as [key, item] (key)}
        <div class="flex items-center gap-1.5 [&>svg]:h-3 [&>svg]:w-3 [&>svg]:text-muted-foreground">
            {#if item.icon && !hideIcon}
                <item.icon />
            {:else}
                <div class="h-2 w-2 shrink-0 rounded-[2px]" style="background-color: var(--color-{key})"></div>
            {/if}
            {item.label}
        </div>
    {/each}
</div>
