<script module lang="ts">
    const WIDTHS = ['w-1/2', 'w-3/4', 'w-1/3', 'w-2/3'];
</script>

<script lang="ts">
    import type { RecordView as View } from '@halogenhq/core';
    import { RecordView } from '@/components/record-view';
    import { Skeleton } from '@/components/ui/skeleton';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';

    let { view, heading, class: className }: { view?: View; heading: string; class: string } = $props();
    const t = useTranslator();
</script>

<div class={className} aria-busy={!view || undefined}>
    {#if view}
        <RecordView {...view} fillsPage={false} />
    {:else}
        <span class="sr-only">{t('actions.modal.loading', { label: heading })}</span>
        <!-- The page of the list doesn't hold the record's entries, so a few stand for them. -->
        <div aria-hidden="true" class="flex flex-col gap-6">
            {#each WIDTHS as width (width)}
                <div class="flex flex-col gap-1">
                    <Skeleton class="h-4 w-20" />
                    <Skeleton class={cn('h-5', width)} />
                </div>
            {/each}
        </div>
    {/if}
</div>
