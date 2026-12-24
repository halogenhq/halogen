<script module lang="ts">
    import { lazyPart } from '@/lib/lazy';

    // The triggers, with the action's menu, tooltip and confirmation, load with the first form action that shows, so
    // that a form without actions, such as the login form, loads none of them.
    const FormActionTrigger = lazyPart(
        () => import('@/components/fields/form-action-trigger.svelte'),
        'FormActionTrigger',
    );
</script>

<script lang="ts">
    import type { FormStore } from '@halogenhq/core';
    import type { Place } from '@/components/fields/form-action-trigger.svelte';
    import Suspense from '@/components/suspense.svelte';
    import { Skeleton } from '@/components/ui/skeleton';
    import type { ShownAction } from './context';

    let {
        shown,
        store,
        place,
        loadingClass,
    }: {
        shown: ShownAction[];
        store: FormStore;
        place: Place;
        // What holds the triggers' place while they load.
        loadingClass: string;
    } = $props();
</script>

<Suspense>
    {#snippet fallback()}<Skeleton class={loadingClass} />{/snippet}
    {#each shown as { action, state } (action.name)}<FormActionTrigger {action} {state} {store} {place} />{/each}
</Suspense>
