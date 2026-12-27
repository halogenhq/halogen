<script lang="ts">
    import { Checkbox } from '@/components/ui/checkbox';
    import { useTranslator } from '@/lib/i18n';
    import { useRow, useRows } from './context';

    const rows = useRows();
    const row = useRow();
    const t = useTranslator();
    const checked = $derived(rows.selected.keys.has(row().key));

    function isShiftEvent(event: Event | undefined) {
        return event instanceof MouseEvent || event instanceof KeyboardEvent ? event.shiftKey : false;
    }
</script>

{#if row().canSelect}
    <Checkbox
        class="transition-none print:hidden"
        aria-label={t('table.selection.select_record', { title: row().title })}
        {checked}
        onCheckedChange={(next: boolean | 'indeterminate', details: { event?: Event }) =>
            rows.selectRow(row().key, next === true, isShiftEvent(details.event))}
    />
{/if}
