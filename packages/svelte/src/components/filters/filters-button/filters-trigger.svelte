<script module lang="ts">
    import { lazyPart } from '@/lib/lazy';

    // The dropdown, the modal or the phone's sheet behind the button loads with the first list that has one.
    const FiltersPopup = lazyPart(() => import('@/components/filters/filters-popup.svelte'), 'FiltersPopup');
</script>

<script lang="ts">
    import type { FiltersProps } from '@/components/filters/table-filters';
    import { FilterButton } from '@/components/patterns/filter-button';
    import Suspense from '@/components/suspense.svelte';

    let props: FiltersProps & { sheet: boolean } = $props();
</script>

<Suspense>
    <FiltersPopup {...props} />
    {#snippet fallback()}
        <FilterButton count={Object.keys(props.values).length} disabled />
    {/snippet}
</Suspense>
