<script lang="ts">
    import TableIcon from '@lucide/svelte/icons/table';
    import { InputGroupButton } from '@/components/ui/input-group';
    import { useTranslator } from '@/lib/i18n';

    // Of a select that chooses from a table too.
    let { label, onclick }: { label: string; onclick: () => void } = $props();
    const t = useTranslator();
</script>

<InputGroupButton size="icon-xs" aria-label={t('forms.fields.select.table_open', { label })} {onclick}>
    <TableIcon />
</InputGroupButton>
