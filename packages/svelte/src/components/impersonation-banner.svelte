<script lang="ts">
    import { afterVisits } from '@halogenhq/core';
    import { router } from '@inertiajs/svelte';
    import Banner from '@/components/patterns/banner.svelte';
    import { Button } from '@/components/patterns/button';
    import { useTranslator } from '@/lib/i18n';
    import { useAuth } from '@/lib/panel-context.svelte';

    // Every page shows it while another user acts as the logged-in one, as the shared `auth.impersonation` tells.
    const auth = useAuth();
    const t = useTranslator();
    let stopping = $state(false);

    // The stop logs the impersonator back in, which a write or a visit still in flight would undo in a session that the
    // cookie holds, as its answer carries the impersonated user's.
    function stop(url: string) {
        stopping = true;
        void afterVisits().then(() =>
            router.delete(url, { onFinish: () => (stopping = false), onSuccess: () => router.flushAll() }),
        );
    }
</script>

{#if auth.current.impersonation && auth.current.user}
    {const { stopUrl } = $derived(auth.current.impersonation)}
    <Banner tone="warning" class="rounded-none border-x-0 border-t-0 px-4 sm:px-6 print:hidden">
        {#snippet actions()}
            <Button type="button" variant="outline" size="sm" disabled={stopping} onclick={() => stop(stopUrl)}>
                {t('auth.impersonation.stop')}
            </Button>
        {/snippet}
        {t('auth.impersonation.banner', { name: auth.current.user.name })}
    </Banner>
{/if}
