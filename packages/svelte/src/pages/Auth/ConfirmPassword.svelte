<script module lang="ts">
    import { translator, type AuthConfirmPasswordProps, type SharedProps } from '@halogenhq/core';
    import { challengeDescription } from '@/components/multi-factor/descriptions';
    import AuthLayout from '@/layouts/auth-layout.svelte';
    import type { PageLayout } from '@/types';

    export const layout = (props: AuthConfirmPasswordProps & SharedProps): PageLayout => {
        const t = translator(props);
        const { provider, hasPassword } = props;
        const withoutProvider = hasPassword ? undefined : 'auth.password_confirmation.no_password';
        const description = provider == null ? withoutProvider : challengeDescription(provider);
        return [
            AuthLayout,
            { title: t('auth.password_confirmation.title'), description: description && t(description) },
        ];
    };
</script>

<script lang="ts">
    import { Form, router } from '@inertiajs/svelte';
    import { AuthLink } from '@/components/auth-link';
    import ChallengeLinks from '@/components/multi-factor/challenge-links.svelte';
    import CodeField from '@/components/multi-factor/code-field.svelte';
    import OtherMethods from '@/components/multi-factor/other-methods.svelte';
    import PasskeyAnswer from '@/components/multi-factor/passkey-answer.svelte';
    import RecoveryCodeField from '@/components/multi-factor/recovery-code-field.svelte';
    import { useRecoveryCode } from '@/components/multi-factor/use-recovery-code.svelte';
    import { Button } from '@/components/patterns/button';
    import SubmitButton from '@/components/submit-button.svelte';
    import { Field, FieldError, FieldGroup, FieldLabel } from '@/components/ui/field';
    import { Input } from '@/components/ui/input';
    import { useTranslator } from '@/lib/i18n';
    import { usePanel } from '@/lib/panel-context.svelte';

    // A logged-in user confirms it's them before an action that requires it. The server then returns to the page that the
    // action ran from, as "Cancel" does. A user with neither a password nor a second factor logs in again instead.
    let {
        url,
        providers,
        provider: current,
        hasPassword,
        hasRecovery,
        resendUrl,
        passkeyOptions,
        cancelUrl,
    }: AuthConfirmPasswordProps = $props();
    const panel = usePanel();
    const t = useTranslator();
    const recovery = useRecoveryCode();
    const provider = $derived(providers.find((candidate) => candidate.id === current) ?? providers[0]);
    const others = $derived(providers.filter((candidate) => candidate.id !== provider?.id));
    const logOut = () => router.post(`${panel.current.path}/logout`, {}, { onSuccess: () => router.flushAll() });
</script>

{#if !provider && !hasPassword}
    <Button class="w-full" onclick={logOut}>{t('auth.password_confirmation.log_in_again')}</Button>
{:else if !recovery.current && provider?.input.type === 'passkey'}
    <PasskeyAnswer {url} provider={provider.id} options={passkeyOptions} />
{:else}
    <Form action={url} method="post" novalidate resetOnError onSuccess={() => router.flushAll()}>
        {#snippet children({ errors, processing })}
            <FieldGroup>
                {#if recovery.current}
                    <RecoveryCodeField error={errors.recovery_code} disabled={processing} />
                {:else if provider?.input.type === 'code'}
                    <input type="hidden" name="provider" value={provider.id} />
                    <CodeField length={provider.input.length} error={errors.code} disabled={processing} />
                {:else}
                    <Field data-invalid={!!errors.password}>
                        <FieldLabel for="confirm-password">
                            {t('auth.password_confirmation.fields.password')}
                        </FieldLabel>
                        <Input
                            id="confirm-password"
                            name="password"
                            type="password"
                            autocomplete="current-password"
                            autofocus
                            required
                            disabled={processing}
                            aria-invalid={!!errors.password}
                        />
                        {#if errors.password}<FieldError>{errors.password}</FieldError>{/if}
                    </Field>
                {/if}
                <SubmitButton pending={processing} class="w-full">
                    {t('auth.password_confirmation.action')}
                </SubmitButton>
            </FieldGroup>
        {/snippet}
    </Form>
{/if}
<ChallengeLinks {resendUrl} {hasRecovery} bind:recovery={recovery.current} />
<OtherMethods {url} providers={others} onChoose={() => (recovery.current = false)} />
<AuthLink href={cancelUrl}>{t('actions.cancel')}</AuthLink>
