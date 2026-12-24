<script lang="ts">
    import { Skeleton } from '@/components/ui/skeleton';
    import { useTranslator } from '@/lib/i18n';

    let { label }: { label: string } = $props();
    const t = useTranslator();
</script>

<div class="flex flex-col gap-3" aria-busy="true">
    <span class="sr-only">{t('infolists.loading', { label })}</span>
    {#each { length: 3 }}<Skeleton aria-hidden="true" class="h-5 w-full" />{/each}
</div>
