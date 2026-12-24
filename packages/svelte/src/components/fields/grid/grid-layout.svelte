<script lang="ts">
    import { tracks, type PerSize } from '@halogenhq/core/grid';
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { cn } from '@/lib/cn';
    import { styleOf } from '@/lib/style';

    // The grid is its own container, so that the same grid in a modal and on a page each lay out by the width they have.
    // A grid that `fits` its content, as a table's cell holds, is none: a container's width ignores its content, and the
    // table would squeeze the cell to nothing.
    let {
        columns,
        fits = false,
        class: className,
        children,
        ...props
    }: SvelteHTMLElements['div'] & { columns: PerSize<number>; fits?: boolean; class?: string } = $props();
    const layout = $derived(tracks(columns, fits));
</script>

<div data-slot="grid-container" class={cn(!fits && '@container')}>
    <div
        data-slot="grid"
        class={cn(
            'empty-lists-parted grid gap-x-4 gap-y-5 max-sm:has-[>*>*>[data-halogen-card]]:gap-y-3',
            layout.className,
            className,
        )}
        style={styleOf(layout.style)}
        {...props}
    >
        {@render children?.()}
    </div>
</div>
