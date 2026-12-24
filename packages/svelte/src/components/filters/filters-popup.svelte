<script lang="ts">
    import FiltersDialog from '@/components/filters/filters-dialog.svelte';
    import FiltersDropdown from '@/components/filters/filters-dropdown.svelte';
    import type { FiltersProps } from '@/components/filters/table-filters';

    let { sheet, ...given }: FiltersProps & { sheet: boolean } = $props();
</script>

{#if sheet || given.layout === 'modal'}
    <FiltersDialog {...given} />
{:else}
    <FiltersDropdown {...given} />
{/if}
