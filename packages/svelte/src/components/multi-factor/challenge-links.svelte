<script lang="ts">
    import { AUTH_LINKS, AuthLinkButton } from '@/components/auth-link';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';

    // Asks for another code, and turns a challenge to a recovery code and back.
    let {
        onResend,
        hasRecovery,
        inDialog = false,
        recovery = $bindable(),
    }: { onResend?: () => void; hasRecovery?: boolean; inDialog?: boolean; recovery: boolean } = $props();
    const t = useTranslator();
    const resend = $derived(recovery ? undefined : onResend);
    const start = $derived(inDialog ? 'self-start' : undefined);
</script>

{#if resend || hasRecovery}
    <div class={cn(AUTH_LINKS, inDialog && 'items-start')}>
        {#if resend}
            <AuthLinkButton class={start} onclick={resend}>{t('auth.multi_factor.challenge.resend')}</AuthLinkButton>
        {/if}
        {#if hasRecovery}
            <AuthLinkButton class={start} onclick={() => (recovery = !recovery)}>
                {t(recovery ? 'auth.multi_factor.challenge.use_code' : 'auth.multi_factor.challenge.use_recovery_code')}
            </AuthLinkButton>
        {/if}
    </div>
{/if}
