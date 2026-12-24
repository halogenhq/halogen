<script module lang="ts">
    export interface DescriptionItem {
        key: string;
        label?: string;
        value?: string;
    }
</script>

<script lang="ts" generics="Item extends DescriptionItem">
    import type { Snippet } from 'svelte';
    import { cn } from '@/lib/cn';

    // Label and value pairs, each stacked, and side by side once the list has the room. The snippets draw what an item's
    // own words don't say.
    let {
        items,
        label,
        value,
        class: className,
    }: { items: Item[]; label?: Snippet<[Item]>; value?: Snippet<[Item]>; class?: string } = $props();
</script>

<div class={cn('@container min-w-0', className)}>
    <dl class="grid gap-4 text-sm">
        {#each items as item (item.key)}
            <div class="grid min-w-0 gap-1 @md:grid-cols-[minmax(--spacing(32),1fr)_minmax(0,2fr)] @md:gap-4">
                <dt class="text-muted-foreground">
                    {#if label}{@render label(item)}{:else}{item.label}{/if}
                </dt>
                <dd class="min-w-0 wrap-anywhere">
                    {#if value}{@render value(item)}{:else}{item.value}{/if}
                </dd>
            </div>
        {/each}
    </dl>
</div>
