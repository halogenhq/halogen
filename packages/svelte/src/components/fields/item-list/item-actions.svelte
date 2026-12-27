<script lang="ts">
    import type { ListAbilities } from '@halogenhq/core/list-fields';
    import CopyIcon from '@lucide/svelte/icons/copy';
    import type { Snippet } from 'svelte';
    import ItemButton from '@/components/fields/item-button.svelte';
    import { SortableButtons } from '@/components/fields/sortable';
    import { useTranslator } from '@/lib/i18n';
    import DeleteItemButton from './delete-item-button.svelte';

    let {
        itemKey,
        heading,
        can,
        confirm,
        onClone,
        onRemove,
        children,
    }: {
        itemKey: string;
        heading: string;
        can: ListAbilities;
        confirm: boolean;
        onClone: () => void;
        onRemove: () => void;
        // Comes before them, such as a block's Edit.
        children?: Snippet;
    } = $props();
    const t = useTranslator();
</script>

{@render children?.()}
{#if can.buttons}<SortableButtons value={itemKey} label={heading} />{/if}
{#if can.clone}
    <ItemButton label={t('forms.fields.repeater.clone', { label: heading })} onclick={onClone}>
        <CopyIcon />
    </ItemButton>
{/if}
{#if can.delete}<DeleteItemButton {heading} {confirm} onDelete={onRemove} />{/if}
