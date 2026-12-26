<script lang="ts">
    import type { PasswordConfirmation } from '@halogenhq/core';
    import { router } from '@inertiajs/svelte';
    import Challenge, { type ChallengeButton, type ChallengeProps } from '@/components/multi-factor/challenge.svelte';
    import { Button } from '@/components/patterns/button';
    import { useTranslator } from '@/lib/i18n';

    // The confirm page's and the dialog's. A user with neither a password nor a second factor logs in again instead.
    let {
        confirmation,
        panelPath,
        recovery = $bindable(),
        ...challenge
    }: Omit<ChallengeProps, 'challenge' | 'submit' | 'withPassword'> & {
        confirmation: PasswordConfirmation;
        panelPath: string;
    } = $props();
    const t = useTranslator();
    const hasFactor = $derived(confirmation.providers.length > 0);
    const logOut = () => router.post(`${panelPath}/logout`, {}, { onSuccess: () => router.flushAll() });
    const logIn = $derived<ChallengeButton>({
        label: t('auth.password_confirmation.log_in_again'),
        props: { type: 'button', onclick: logOut },
    });
</script>

{#if !hasFactor && !confirmation.hasPassword}
    {#if challenge.footer}
        {@render challenge.footer(logIn)}
    {:else}
        <Button {...logIn.props} class="w-full">{logIn.label}</Button>
    {/if}
{:else}
    <Challenge
        challenge={confirmation}
        submit={t('auth.password_confirmation.action')}
        withPassword={!hasFactor}
        bind:recovery
        {...challenge}
    />
{/if}
