<script lang="ts">
    import type { ActionItem, ActionView } from '@halogenhq/core';
    import { ActionGroupMenu } from '@/components/actions/action-group-menu';
    import { ActionTrigger } from '@/components/actions/action-trigger';
    import type { ActionRun } from '@/lib/use-action-key-bindings.svelte';

    let {
        item,
        shown,
        view,
        inline = false,
        row,
        title,
    }: {
        item: ActionItem;
        shown: ActionRun;
        view: ActionView;
        inline?: boolean;
        // The key of the table's row that they are on, and the title of its record.
        row?: string;
        title?: string;
    } = $props();
    const { states, running, run } = $derived(shown);
</script>

{#if 'group' in item}
    <ActionGroupMenu group={item} {states} {running} {inline} {row} {title} onRun={run} />
{:else if states[item.name]}
    <ActionTrigger
        action={item}
        state={states[item.name]}
        {view}
        running={running === item.name}
        {inline}
        onRun={(trigger) => run(item, trigger)}
    />
{/if}
