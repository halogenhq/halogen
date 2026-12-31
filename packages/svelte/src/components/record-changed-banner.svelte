<script lang="ts">
    import type { RecordChange } from '@halogenhq/core/realtime';
    import Banner from '@/components/patterns/banner.svelte';
    import { Button } from '@/components/patterns/button';
    import { useTranslator } from '@/lib/i18n';

    // Shows where another save changed a field that the user changed too, such as one of their own that a page from the
    // history came before, or once another user deleted the record. A save that conflicts with nothing is in the form
    // already, and says nothing.
    let { change, conflicts, onReview }: { change: RecordChange | null; conflicts: number; onReview: () => void } =
        $props();
    const t = useTranslator();
    const name = $derived(change?.by?.name ?? t('realtime.someone'));
</script>

{#if change?.deleted}
    <Banner tone="danger">{t('realtime.deleted_by', { name })}</Banner>
{:else if conflicts > 0}
    <Banner tone="warning">
        {#snippet actions()}
            <Button type="button" variant="outline" size="sm" onclick={() => onReview()}>
                {t('realtime.review_changes')}
            </Button>
        {/snippet}
        {t('realtime.saved_by', { name })}
    </Banner>
{/if}
