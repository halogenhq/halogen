<script lang="ts">
    import type { FormStore } from '@halogenhq/core';
    import { ExtraActions, ItemActions } from '@/components/fields/item-list';
    import type { RowProps } from './row.svelte';

    let { row, item, heading }: { row: RowProps; item: FormStore; heading: string } = $props();
</script>

{#if row.component.extraItemActions}<ExtraActions actions={row.component.extraItemActions} {item} />{/if}
<ItemActions
    index={row.index}
    count={row.count}
    {heading}
    can={row.can}
    confirm={!!row.component.requiresDeleteConfirmation}
    onMove={(to) => row.edit.move(row.index, to)}
    onClone={() => row.clone(row.index)}
    onRemove={() => row.edit.remove(row.index, heading)}
/>
