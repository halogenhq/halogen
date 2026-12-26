<script module lang="ts">
    import { translator, type AuthMultiFactorChallengeProps, type SharedProps } from '@halogenhq/core';
    import { challengeDescription } from '@halogenhq/core/password-confirmation';
    import AuthLayout from '@/layouts/auth-layout.svelte';
    import type { PageLayout } from '@/types';

    export const layout = (props: AuthMultiFactorChallengeProps & SharedProps): PageLayout => {
        const t = translator(props);
        const description = challengeDescription(props.provider);
        return [
            AuthLayout,
            { title: t('auth.multi_factor.challenge.title'), description: description && t(description) },
        ];
    };
</script>

<script lang="ts">
    import { AuthLink } from '@/components/auth-link';
    import LogOutButton from '@/components/auth/log-out-button.svelte';
    import Challenge from '@/components/multi-factor/challenge.svelte';
    import { resendCode, useChallengeVisit } from '@/components/multi-factor/challenge-answer.svelte';
    import { useRecoveryCode } from '@/components/multi-factor/use-recovery-code.svelte';
    import { useTranslator } from '@/lib/i18n';

    // The second step of a login, or of a session that logged in elsewhere. The way out leads back to the login, or logs
    // the session out.
    let challenge: AuthMultiFactorChallengeProps = $props();
    const t = useTranslator();
    const recovery = useRecoveryCode();
    const { form, send } = useChallengeVisit(() => challenge.url);
</script>

<Challenge
    {challenge}
    {form}
    submit={t('auth.multi_factor.challenge.verify')}
    bind:recovery={recovery.current}
    onSend={send}
    onResend={(provider) => resendCode(challenge.resendUrl, provider)}
/>
{#if challenge.isLoggedIn}
    <LogOutButton />
{:else}
    <AuthLink href={challenge.loginUrl}>{t('auth.multi_factor.challenge.back')}</AuthLink>
{/if}
