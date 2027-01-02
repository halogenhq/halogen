<script lang="ts">
    import type { FileUpload } from '@halogenhq/core';
    import type { FileItemValue } from '@halogenhq/core/files';
    import type { Snippet } from 'svelte';
    import type { FileOpeners } from '@/components/files/use-file-viewer.svelte';
    import { ItemActions, ItemContent, ItemHeader, ItemMedia, ItemTitle } from '@/components/ui/item';
    import FileLinks from './file-links.svelte';
    import FileThumbnail from './file-thumbnail.svelte';

    // What a `FileBox` holds of a file.
    let {
        item,
        layout,
        component,
        open,
        handle,
        moves,
        children: buttons,
    }: {
        item: FileItemValue;
        layout: string;
        component: FileUpload;
        open?: ReturnType<FileOpeners['opener']>;
        // The list's.
        handle?: Snippet;
        // The buttons that move it.
        moves?: Snippet;
        children: Snippet;
    } = $props();
</script>

{#snippet links()}
    <FileLinks {item} {component} {open} />
    {@render buttons()}
{/snippet}

<!-- A portrait's buttons sit on its corner, as a profile picture's editor puts them, rather than under it. Their tray is
opaque over the picture, on the surface the field shows. A space between them would keep `empty:` from matching. -->
{#if layout === 'avatar'}
    <FileThumbnail preview={item.preview} class="size-18 rounded-full" />
    <span class="sr-only">{item.label}</span>
    <div
        class="absolute -end-1 -bottom-1 flex items-center rounded-lg border bg-card p-0.5 shadow-xs not-has-[>*]:hidden in-data-halogen-modal:bg-popover in-data-halogen-sheet:bg-popover"
    >
        {@render handle?.()}
        {@render links()}
    </div>
{:else if layout === 'grid'}
    <ItemHeader class="relative">
        <FileThumbnail preview={item.preview} class="aspect-square size-auto w-full" />
        <!-- The card's line has no room for them. -->
        {#if moves}
            <div
                class="absolute end-1 bottom-1 flex items-center rounded-lg border bg-card p-0.5 shadow-xs in-data-halogen-modal:bg-popover in-data-halogen-sheet:bg-popover"
            >
                {@render moves()}
            </div>
        {/if}
    </ItemHeader>
    {@render handle?.()}
    <ItemContent class="min-w-20">
        <ItemTitle class="max-w-full"><span class="truncate">{item.label}</span></ItemTitle>
    </ItemContent>
    <ItemActions class="ms-auto gap-1 not-has-[>*]:hidden">{@render links()}</ItemActions>
{:else}
    {@render handle?.()}
    <ItemMedia variant="image"><FileThumbnail preview={item.preview} /></ItemMedia>
    <!-- The buttons go under a name that they would leave too little room. -->
    <ItemContent class={moves ? 'min-w-24' : 'min-w-40'}>
        <ItemTitle class="max-w-full"><span class="truncate">{item.label}</span></ItemTitle>
    </ItemContent>
    <ItemActions class="ms-auto not-has-[>*]:hidden">
        <FileLinks {item} {component} {open} />
        {@render moves?.()}
        {@render buttons()}
    </ItemActions>
{/if}
