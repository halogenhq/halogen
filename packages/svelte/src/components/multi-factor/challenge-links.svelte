<script lang="ts">
    import { router } from '@inertiajs/svelte';
    import { AUTH_LINKS, AuthLinkButton } from '@/components/auth-link';
    import { useTranslator } from '@/lib/i18n';

    // Asks for another code, and turns a challenge to a recovery code and back.
    let {
        resendUrl,
        hasRecovery,
        recovery = $bindable(),
    }: { resendUrl?: string | null; hasRecovery?: boolean; recovery: boolean } = $props();
    const t = useTranslator();
    const resend = $derived(recovery ? undefined : resendUrl);
</script>

{#if resend || hasRecovery}
    <div class={AUTH_LINKS}>
        {#if resend}
            <AuthLinkButton onclick={() => router.post(resend, {}, { preserveScroll: true, preserveState: true })}>
                {t('auth.multi_factor.challenge.resend')}
            </AuthLinkButton>
        {/if}
        {#if hasRecovery}
            <AuthLinkButton onclick={() => (recovery = !recovery)}>
                {t(recovery ? 'auth.multi_factor.challenge.use_code' : 'auth.multi_factor.challenge.use_recovery_code')}
            </AuthLinkButton>
        {/if}
    </div>
{/if}
