<script module lang="ts">
    import { lazyPart } from '@/lib/lazy';

    const PasswordConfirmationDialog = lazyPart(
        () => import('@/components/password-confirmation-dialog.svelte'),
        'PasswordConfirmationDialog',
    );
</script>

<script lang="ts">
    import { getConfirmation, subscribeToConfirmation } from '@halogenhq/core/password-confirmation';
    import Suspense from '@/components/suspense.svelte';
    import { useSnapshot } from '@/lib/use-snapshot.svelte';

    // Beside the page, since any action of it may ask, over whatever is open.
    const asked = useSnapshot({ subscribe: subscribeToConfirmation, getSnapshot: getConfirmation }, (shown) => shown);
</script>

{#if asked.current}
    {@const { open, confirmation, panelPath, loading } = asked.current}
    <Suspense>
        <PasswordConfirmationDialog {open} {confirmation} {panelPath} {loading} />
    </Suspense>
{/if}
