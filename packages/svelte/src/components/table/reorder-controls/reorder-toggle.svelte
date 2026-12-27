<script lang="ts">
    import ArrowDownUpIcon from '@lucide/svelte/icons/arrow-down-up';
    import CheckIcon from '@lucide/svelte/icons/check';
    import { DisabledTrigger } from '@/components/actions/action-trigger';
    import { Button } from '@/components/patterns/button';
    import { useTranslator } from '@/lib/i18n';
    import { reorderChunk, treeReorderChunk } from './chunk';

    // The server writes every record's position, so the rows move only while the list shows them all in the table's order.
    // The rows' code starts loading as the pointer or the focus reaches the button.
    let {
        reordering,
        inTableOrder,
        nested,
        onToggle,
    }: {
        reordering: boolean;
        inTableOrder: boolean;
        // Whether the rows stand in a tree.
        nested: boolean;
        onToggle: (reordering: boolean) => void;
    } = $props();

    const t = useTranslator();
    const load = () => void (nested ? treeReorderChunk() : reorderChunk());
</script>

{#if !reordering && !inTableOrder}
    <DisabledTrigger button={{ size: 'md' }} reason={t('table.reorder.unavailable')}>
        <ArrowDownUpIcon aria-hidden="true" />
        {t('table.reorder.enable')}
    </DisabledTrigger>
{:else}
    <Button
        variant={reordering ? 'default' : 'outline'}
        onpointerenter={load}
        onfocus={load}
        onclick={() => onToggle(!reordering)}
    >
        {#if reordering}
            <CheckIcon aria-hidden="true" />
        {:else}
            <ArrowDownUpIcon aria-hidden="true" />
        {/if}
        {t(reordering ? 'table.reorder.disable' : 'table.reorder.enable')}
    </Button>
{/if}
