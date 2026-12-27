<script module lang="ts">
    import { lazyPart } from '@/lib/lazy';

    const IdleDialog = lazyPart(() => import('@/components/idle-dialog.svelte'), 'IdleDialog');
</script>

<script lang="ts">
    import Suspense from '@/components/suspense.svelte';
    import { usePanel } from '@/lib/panel-context.svelte';
    import { useIsHydrated } from '@/lib/use-hydrated.svelte';

    // Beside the page, whose layout may be a host's own. The server ends an idle login without it too.
    const panel = usePanel();
    const isHydrated = useIsHydrated();
</script>

{#if isHydrated.current && panel.current?.reportsActivity}
    <Suspense>
        {#snippet failed()}{/snippet}
        <IdleDialog />
    </Suspense>
{/if}
