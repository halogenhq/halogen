<script lang="ts">
    import type { Snippet } from 'svelte';
    import { Tip } from '@/components/patterns/tip';
    import { cn } from '@/lib/cn';

    // Only cut text has a tooltip, since the rest shows whole.
    let {
        of,
        class: className,
        children: text,
    }: {
        // What the line shows, which it measures again once this changes.
        of: unknown;
        class?: string;
        children: Snippet;
    } = $props();
    let line = $state<HTMLSpanElement>();
    let cut = $state(false);

    $effect(() => {
        void of;
        const element = line;
        if (!element) return;
        const measure = () => (cut = element.scrollWidth > element.clientWidth);
        const observer = new ResizeObserver(measure);
        observer.observe(element);
        measure();
        return () => observer.disconnect();
    });
</script>

<span bind:this={line} class={cn('block truncate', className)}>
    {#if cut}
        <Tip type="label" {text} class="cursor-default">
            {#snippet render({ props })}<span {...props}>{@render text()}</span>{/snippet}
        </Tip>
    {:else}
        {@render text()}
    {/if}
</span>
