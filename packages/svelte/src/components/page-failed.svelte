<script lang="ts">
    import CircleAlertIcon from '@lucide/svelte/icons/circle-alert';
    import { Button } from '@/components/patterns/button';
    import EmptyState from '@/components/patterns/empty-state.svelte';
    import { useTranslator } from '@/lib/i18n';

    // In the place of a page's content that threw as it drew. The panel around it goes on.
    let { retry }: { retry: () => void } = $props();
    const t = useTranslator();
</script>

<div role="alert">
    <EmptyState title={t('errors.page_failed')} description={t('errors.descriptions.page_failed')}>
        {#snippet icon()}<CircleAlertIcon />{/snippet}
        {#snippet actions()}
            <Button variant="outline" onclick={() => window.location.reload()}>{t('errors.actions.reload')}</Button>
            <Button onclick={() => retry()}>{t('errors.actions.retry')}</Button>
        {/snippet}
    </EmptyState>
</div>
