<script lang="ts">
    import type { Action, RecordActionState } from '@halogenhq/core';
    import { actionLabel } from '@halogenhq/core/action-items';
    import { ActionIcon } from '@/components/actions/builtin-actions';
    import Spinner from '@/components/patterns/spinner.svelte';
    import { useTranslator } from '@/lib/i18n';
    import LoadedMenuBadge from './loaded-menu-badge.svelte';
    import MenuBadge from './menu-badge.svelte';

    let {
        action,
        state,
        running,
        bulk,
    }: { action: Action; state: RecordActionState; running: boolean; bulk: boolean } = $props();
    const t = useTranslator();
</script>

{#if running}<Spinner />{:else}<ActionIcon {action} />{/if}
<span class="flex flex-col">
    {actionLabel(action, t, bulk)}{#if state.disabled && state.tooltip}
        <span class="text-xs text-muted-foreground">
            {state.tooltip}
        </span>
    {/if}
</span>
{#if action.countBadge}<LoadedMenuBadge {action} />{:else if action.badge}<MenuBadge badge={action.badge} />{/if}
