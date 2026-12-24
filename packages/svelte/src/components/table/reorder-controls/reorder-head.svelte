<script lang="ts">
    import { TableHead } from '@/components/ui/table';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';

    let { class: className, rowSpan }: { rowSpan?: number; class?: string } = $props();
    const t = useTranslator();
</script>

<TableHead class={cn('w-9', className)} rowspan={rowSpan}>
    <span class="sr-only">{t('forms.fields.sortable.column')}</span>
</TableHead>
