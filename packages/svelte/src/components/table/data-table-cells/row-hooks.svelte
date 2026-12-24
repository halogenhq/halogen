<script lang="ts">
    import { RenderHook } from '@/components/render-hook';
    import { useRow, useRows } from './context';

    // What the host's render hooks put beside a row's actions, for a place that holds the actions in a menu.
    const rows = useRows();
    const row = useRow();
</script>

{#if rows.hasHooks}
    <div class="flex items-center justify-end gap-2">
        <RenderHook hook="tableRecordActionsBefore" recordKey={row().key} />
        <RenderHook hook="tableRecordActionsAfter" recordKey={row().key} />
    </div>
{/if}
