<script module lang="ts">
    import { lazyPart } from '@/lib/lazy';

    const Toaster = lazyPart(() => import('@/components/toaster.svelte'), 'Toaster');
</script>

<script lang="ts">
    import { hasToasts, subscribeToToasts } from '@halogenhq/core';
    import type { Component } from 'svelte';
    import IdlePrompt from '@/components/idle-prompt.svelte';
    import LeavePrompt from '@/components/leave-prompt.svelte';
    import PasswordConfirmationPrompt from '@/components/password-confirmation-prompt.svelte';
    import Suspense from '@/components/suspense.svelte';
    import { useSnapshot } from '@/lib/use-snapshot.svelte';

    // Inertia's app, and beside it what outlives its pages. The `Toaster` mounts with the first toast
    // (`requestToaster`).
    let { App, props }: { App: Component<any>; props: object } = $props();
    const toasts = useSnapshot({ subscribe: subscribeToToasts, getSnapshot: hasToasts }, (shown) => shown);
</script>

<App {...props} />
{#if toasts.current}
    <Suspense><Toaster /></Suspense>
{/if}
<LeavePrompt />
<IdlePrompt />
<PasswordConfirmationPrompt />
