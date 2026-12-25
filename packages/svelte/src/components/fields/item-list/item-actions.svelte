<script lang="ts">
    import type { ListAbilities } from '@halogenhq/core/list-fields';
    import ArrowDownIcon from '@lucide/svelte/icons/arrow-down';
    import ArrowUpIcon from '@lucide/svelte/icons/arrow-up';
    import CopyIcon from '@lucide/svelte/icons/copy';
    import type { Snippet } from 'svelte';
    import ItemButton from '@/components/fields/item-button.svelte';
    import { useTranslator } from '@/lib/i18n';
    import DeleteItemButton from './delete-item-button.svelte';

    let {
        index,
        count,
        heading,
        can,
        confirm,
        onMove,
        onClone,
        onRemove,
        children,
    }: {
        index: number;
        count: number;
        heading: string;
        can: ListAbilities;
        confirm: boolean;
        onMove: (to: number) => void;
        onClone: () => void;
        onRemove: () => void;
        // Comes before them, such as a block's Edit.
        children?: Snippet;
    } = $props();
    const t = useTranslator();
</script>

{@render children?.()}
{#if can.buttons}
    <ItemButton
        label={t('forms.fields.repeater.move_up', { label: heading })}
        disabled={index === 0}
        onclick={() => onMove(index - 1)}
    >
        <ArrowUpIcon />
    </ItemButton>
    <ItemButton
        label={t('forms.fields.repeater.move_down', { label: heading })}
        disabled={index === count - 1}
        onclick={() => onMove(index + 1)}
    >
        <ArrowDownIcon />
    </ItemButton>
{/if}
{#if can.clone}
    <ItemButton label={t('forms.fields.repeater.clone', { label: heading })} onclick={onClone}>
        <CopyIcon />
    </ItemButton>
{/if}
{#if can.delete}<DeleteItemButton {heading} {confirm} onDelete={onRemove} />{/if}
