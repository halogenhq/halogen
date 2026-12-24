<script lang="ts">
    import { recordKey, recordTitle, type ActionItem } from '@halogenhq/core';
    import { hasShownAction, recordActionRun } from '@halogenhq/core/action-items';
    import { actionsOf } from '@halogenhq/core/action-run';
    import { useTranslator } from '@/lib/i18n';
    import { toast } from '@/lib/toast';
    import ItemTrigger from './item-trigger.svelte';
    import type { RowActionsProps } from './run';

    let { slots, reserved, only, view, inline, ...props }: RowActionsProps = $props();
    const t = useTranslator();
    const shown = $derived(recordActionRun(props, t, toast));

    // A row's one button has no frame or color, so that a page of them stays quieter than its titles. The action's color
    // fills the button that confirms it.
    function quiet(item: ActionItem): ActionItem {
        return 'group' in item || item.view
            ? item
            : { ...item, view: 'link', size: item.size ?? 'md', color: undefined };
    }

    // A slot that this row leaves empty, but another row fills, keeps its room (see `rowSlots`).
    function slotOf(name: 'primary' | 'menu') {
        const item = slots[name];
        if (!item || (only && only !== name)) return [];
        if (hasShownAction(item, shown.states)) {
            return [{ name, item: name === 'primary' ? quiet(item) : item, shown, isHeld: false }];
        }
        if (!reserved[name] || only) return [];
        // An invisible copy of the slot's trigger, which holds its width.
        const states = Object.fromEntries(actionsOf([item]).map((action) => [action.name, {}]));
        return [{ name, item, shown: { states, running: undefined, run: () => {} }, isHeld: true }];
    }
    const drawn = $derived([...slotOf('primary'), ...slotOf('menu')]);
    const on = $derived({
        view,
        inline,
        row: recordKey(props.resource, props.record),
        title: recordTitle(props.resource, props.record),
    });
</script>

<div class="flex items-center justify-end gap-1">
    {#each drawn as slot (slot.name)}
        {#if slot.isHeld}
            <span class="invisible" aria-hidden="true">
                <ItemTrigger item={slot.item} shown={slot.shown} {...on} />
            </span>
        {:else}
            <ItemTrigger item={slot.item} shown={slot.shown} {...on} />
        {/if}
    {/each}
</div>
