<script lang="ts">
    import { Skeleton } from '@/components/ui/skeleton';
    import { useTranslator } from '@/lib/i18n';

    // Holds the place of a lazy column's value, which arrives after the row once the table shows.
    let { label }: { label: string } = $props();
    const t = useTranslator();
</script>

<span class="inline-flex">
    <Skeleton aria-hidden="true" class="h-4 w-16" />
    <span class="sr-only">{t('table.lazy_value', { label })}</span>
</span>
