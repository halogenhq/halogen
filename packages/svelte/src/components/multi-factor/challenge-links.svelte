<script lang="ts">
    import { AUTH_LINKS, AuthLinkButton } from '@/components/auth-link';
    import { useTranslator } from '@/lib/i18n';

    // Asks for another code, and turns a challenge to a recovery code and back.
    let {
        onResend,
        hasRecovery,
        recovery = $bindable(),
    }: { onResend?: () => void; hasRecovery?: boolean; recovery: boolean } = $props();
    const t = useTranslator();
    const resend = $derived(recovery ? undefined : onResend);
</script>

{#if resend || hasRecovery}
    <div class={AUTH_LINKS}>
        {#if resend}
            <AuthLinkButton onclick={resend}>{t('auth.multi_factor.challenge.resend')}</AuthLinkButton>
        {/if}
        {#if hasRecovery}
            <AuthLinkButton onclick={() => (recovery = !recovery)}>
                {t(recovery ? 'auth.multi_factor.challenge.use_code' : 'auth.multi_factor.challenge.use_recovery_code')}
            </AuthLinkButton>
        {/if}
    </div>
{/if}
