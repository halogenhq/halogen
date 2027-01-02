<script lang="ts">
    import type { ListAbilities } from '@halogenhq/core/list-fields';
    import CopyIcon from '@lucide/svelte/icons/copy';
    import type { Snippet } from 'svelte';
    import ItemButton from '@/components/fields/item-button.svelte';
    import { MovesMenu, SortableMoves } from '@/components/fields/moves-menu';
    import { SortableButtons } from '@/components/fields/sortable';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';
    import DeleteItemButton from './delete-item-button.svelte';

    let {
        itemKey,
        heading,
        can,
        confirm,
        inTable = false,
        onClone,
        onRemove,
        children,
    }: {
        itemKey: string;
        heading: string;
        can: ListAbilities;
        confirm: boolean;
        inTable?: boolean;
        onClone: () => void;
        onRemove: () => void;
        // Comes before them, such as a block's Edit.
        children?: Snippet;
    } = $props();
    const t = useTranslator();

    // A table's row folds the moves into a menu, unless the rows stack or the table is wide.
    const FOLDS = { buttons: '@xl/rows:@max-5xl/rows:hidden', menu: '@max-xl/rows:hidden @5xl/rows:hidden' };
</script>

{@render children?.()}
{#if can.buttons}
    <div class={cn('contents', inTable && FOLDS.buttons)}>
        <SortableButtons value={itemKey} label={heading} />
    </div>
{/if}
{#if can.clone}
    <ItemButton label={t('forms.fields.repeater.clone', { label: heading })} onclick={onClone}>
        <CopyIcon />
    </ItemButton>
{/if}
{#if can.delete}<DeleteItemButton {heading} {confirm} onDelete={onRemove} />{/if}
{#if can.buttons && inTable}
    <div class={FOLDS.menu}>
        <MovesMenu title={heading}><SortableMoves value={itemKey} /></MovesMenu>
    </div>
{/if}
