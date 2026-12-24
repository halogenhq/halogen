<script lang="ts">
    import { Skeleton } from '@/components/ui/skeleton';
    import { useTranslator } from '@/lib/i18n';

    let { rows }: { rows: number } = $props();
    const t = useTranslator();
</script>

<div aria-busy="true" class="flex flex-col gap-4 px-4 py-3">
    <span class="sr-only">{t('notifications.loading')}</span>
    {#each { length: rows }}
        <div class="flex gap-3">
            <Skeleton class="size-5 rounded-full" />
            <div class="flex flex-1 flex-col gap-2">
                <Skeleton class="h-4 w-2/3" />
                <Skeleton class="h-3 w-1/3" />
            </div>
        </div>
    {/each}
</div>
