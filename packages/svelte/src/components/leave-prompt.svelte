<script module lang="ts">
    import { lazyPart } from '@/lib/lazy';

    const DiscardDialog = lazyPart(() => import('@/components/actions/discard-dialog.svelte'), 'DiscardDialog');
</script>

<script lang="ts">
    import { getLeaving, keepEditing, leave, subscribeToLeaving } from '@halogenhq/core';
    import { router } from '@inertiajs/svelte';
    import { setContext } from 'svelte';
    import Suspense from '@/components/suspense.svelte';
    import { PANEL_CONTEXT, panelContext, type PanelContext } from '@/lib/panel-context.svelte';
    import { useSnapshot } from '@/lib/use-snapshot.svelte';

    // Asks before a visit leaves a changed form (`useUnsavedChanges`). It sits beside the page, whose layout may be a
    // host's own, and speaks the language of the page that the user leaves.
    const leaving = useSnapshot({ subscribe: subscribeToLeaving, getSnapshot: getLeaving }, (shown) => shown);
    const page = panelContext();
    setContext<PanelContext>(PANEL_CONTEXT, {
        ...page,
        locale: {
            get current() {
                return leaving.current?.locale ?? page.locale.current;
            },
        },
    });
    $effect(() => router.on('navigate', keepEditing));
</script>

{#if leaving.current}
    <Suspense>
        <DiscardDialog open={leaving.current.open} onKeep={keepEditing} onDiscard={leave} />
    </Suspense>
{/if}
