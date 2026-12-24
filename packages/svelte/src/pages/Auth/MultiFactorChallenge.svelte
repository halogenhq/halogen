<script module lang="ts">
    import { translator, type AuthMultiFactorChallengeProps, type SharedProps } from '@halogenhq/core';
    import { challengeDescription } from '@/components/multi-factor/descriptions';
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
    import { Form, router } from '@inertiajs/svelte';
    import { AuthLink } from '@/components/auth-link';
    import LogOutButton from '@/components/auth/log-out-button.svelte';
    import ChallengeLinks from '@/components/multi-factor/challenge-links.svelte';
    import CodeField from '@/components/multi-factor/code-field.svelte';
    import OtherMethods from '@/components/multi-factor/other-methods.svelte';
    import PasskeyAnswer from '@/components/multi-factor/passkey-answer.svelte';
    import RecoveryCodeField from '@/components/multi-factor/recovery-code-field.svelte';
    import { useRecoveryCode } from '@/components/multi-factor/use-recovery-code.svelte';
    import SubmitButton from '@/components/submit-button.svelte';
    import { FieldGroup } from '@/components/ui/field';
    import { useTranslator } from '@/lib/i18n';

    // The second step of a login, or of a session that logged in elsewhere. The way out leads back to the login, or logs
    // the session out.
    let {
        providers,
        provider: current,
        url,
        resendUrl,
        passkeyOptions,
        hasRecovery,
        isLoggedIn,
        loginUrl,
    }: AuthMultiFactorChallengeProps = $props();
    const t = useTranslator();
    const recovery = useRecoveryCode();
    const provider = $derived(providers.find((candidate) => candidate.id === current) ?? providers[0]);
    const others = $derived(providers.filter((candidate) => candidate.id !== provider?.id));
</script>

{#if recovery.current || provider?.input.type !== 'passkey'}
    <Form action={url} method="post" novalidate resetOnError onSuccess={() => router.flushAll()}>
        {#snippet children({ errors, processing })}
            <FieldGroup>
                <input type="hidden" name="provider" value={provider?.id ?? ''} />
                {#if recovery.current || provider?.input.type !== 'code'}
                    <RecoveryCodeField error={errors.recovery_code} disabled={processing} />
                {:else}
                    <CodeField length={provider.input.length} error={errors.code} disabled={processing} />
                {/if}
                <SubmitButton pending={processing} class="w-full">
                    {t('auth.multi_factor.challenge.verify')}
                </SubmitButton>
            </FieldGroup>
        {/snippet}
    </Form>
{:else}
    <PasskeyAnswer {url} provider={provider.id} options={passkeyOptions} />
{/if}
<ChallengeLinks {resendUrl} {hasRecovery} bind:recovery={recovery.current} />
<OtherMethods {url} providers={others} onChoose={() => (recovery.current = false)} />
{#if isLoggedIn}
    <LogOutButton />
{:else}
    <AuthLink href={loginUrl}>{t('auth.multi_factor.challenge.back')}</AuthLink>
{/if}
