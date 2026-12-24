<script lang="ts">
    import type { Snippet } from 'svelte';
    import { Item, ItemActions, ItemContent, ItemHeader, ItemMedia, ItemTitle } from '@/components/ui/item';
    import { cn } from '@/lib/cn';
    import FileThumbnail from './file-thumbnail.svelte';

    // A file that waits for the image editor, uploads or failed to.
    let {
        name,
        layout,
        action,
        children: status,
    }: { name: string; layout: string; action?: Snippet; children: Snippet } = $props();
</script>

<Item variant="outline" size={layout === 'grid' ? 'xs' : 'sm'}>
    {#snippet render({ props })}
        <li {...props}>
            {#if layout === 'grid'}
                <ItemHeader><FileThumbnail class="aspect-square size-auto w-full" /></ItemHeader>
            {:else}
                <ItemMedia variant="image" class={cn(layout === 'avatar' && 'size-18! rounded-full')}>
                    <FileThumbnail class="size-full" />
                </ItemMedia>
            {/if}
            <ItemContent class="min-w-0">
                <ItemTitle class="max-w-full"><span class="truncate">{name}</span></ItemTitle>
                {@render status()}
            </ItemContent>
            {#if action}<ItemActions>{@render action()}</ItemActions>{/if}
        </li>
    {/snippet}
</Item>
