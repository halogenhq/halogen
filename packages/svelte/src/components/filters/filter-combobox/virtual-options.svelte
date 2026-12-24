<script module lang="ts">
    // Beyond each edge of the view, so that a quick scroll shows no gap.
    const OVERSCAN = 4;
</script>

<script lang="ts">
    import type { FilterOption } from '@halogenhq/core/filters';
    import { ComboboxList } from '@ui-sdk/svelte/combobox';
    import FilterOptionItem from './filter-option.svelte';

    // The rows of a long list that are in view alone.
    let { multiple }: { multiple: boolean } = $props();

    let list = $state<HTMLElement | null>(null);
    let scrollTop = $state(0);
    let row = $state(36);

    function hold(element: HTMLElement) {
        list = element;
        return () => (list = null);
    }

    // The rows are as high as the density's controls, which each row that shows tells.
    function measure(option: HTMLElement) {
        if (option.offsetHeight) row = option.offsetHeight;
    }

    function inView(items: FilterOption[]) {
        const height = list?.clientHeight || 288;
        const start = Math.max(0, Math.floor(scrollTop / row) - OVERSCAN);
        const end = Math.min(items.length, Math.ceil((scrollTop + height) / row) + OVERSCAN);
        return items.slice(start, end).map((choice, offset) => ({ choice, index: start + offset }));
    }

    // Scrolls the row at `index` into the view, which renders it.
    export function reveal(index: number) {
        if (!list || index < 0) return;
        const top = index * row;
        if (top < list.scrollTop) list.scrollTop = top;
        else if (top + row > list.scrollTop + list.clientHeight) list.scrollTop = top + row - list.clientHeight;
    }
</script>

<ComboboxList
    class="relative max-h-72 overflow-y-auto overscroll-contain p-1 group-data-[presentation=sheet]/combobox-content:max-h-none group-data-[presentation=sheet]/combobox-content:flex-1"
    onscroll={(event: Event) => (scrollTop = (event.currentTarget as HTMLElement).scrollTop)}
    {@attach hold}
>
    {#snippet children({ items })}
        <div class="relative" style:height={`${items.length * row}px`}>
            {#each inView(items as FilterOption[]) as { choice, index } (choice.value)}
                <FilterOptionItem {choice} {multiple} {index} style={`top: ${index * row}px`} {@attach measure} />
            {/each}
        </div>
    {/snippet}
</ComboboxList>
