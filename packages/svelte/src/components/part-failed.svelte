<script lang="ts">
    import { getContext } from 'svelte';
    import FailedNotice from '@/components/failed-notice.svelte';
    import { PANEL_CONTEXT, type PanelContext } from '@/lib/panel-context.svelte';

    let { retry }: { retry: () => void } = $props();
    // A toast's place is outside the panel's messages.
    const context = getContext<PanelContext | undefined>(PANEL_CONTEXT);
</script>

{#if context}<FailedNotice {retry}>{context.locale.current.t('errors.descriptions.part_failed')}</FailedNotice>{/if}
