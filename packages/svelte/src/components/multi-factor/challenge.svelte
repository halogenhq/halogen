<script module lang="ts">
    import type { PasswordConfirmation } from '@halogenhq/core';
    import type { ChallengeAnswer, SendAnswer } from '@/components/multi-factor/challenge-answer.svelte';

    export type ChallengeProps = {
        challenge: Pick<
            PasswordConfirmation,
            'url' | 'providers' | 'provider' | 'resendUrl' | 'passkeyOptions' | 'hasRecovery'
        >;
        form: { errors: ChallengeAnswer; processing: boolean };
        submit: string;
        // Whether the answer is a recovery code, in place of the factor's.
        recovery: boolean;
        // Whether a user without a second factor answers with their password.
        withPassword?: boolean;
        onSend: SendAnswer;
        onResend: (provider: string) => void;
        // Shows another of the user's factors where the challenge is, in place of a visit to its page.
        onChoose?: (provider: string) => void;
    };
</script>

<script lang="ts">
    import ChallengeLinks from '@/components/multi-factor/challenge-links.svelte';
    import CodeField from '@/components/multi-factor/code-field.svelte';
    import OtherMethods from '@/components/multi-factor/other-methods.svelte';
    import PasskeyAnswer from '@/components/multi-factor/passkey-answer.svelte';
    import PasswordField from '@/components/multi-factor/password-field.svelte';
    import RecoveryCodeField from '@/components/multi-factor/recovery-code-field.svelte';
    import SubmitButton from '@/components/submit-button.svelte';
    import { FieldGroup } from '@/components/ui/field';

    // What the user answers to prove who they are: at the login, on the confirm page and in the dialog over an action.
    let {
        challenge,
        form,
        submit,
        recovery = $bindable(),
        withPassword = false,
        onSend,
        onResend,
        onChoose,
    }: ChallengeProps = $props();
    // A wrong answer empties the field, which takes the focus again.
    let attempt = $state(0);
    const provider = $derived(
        challenge.providers.find((candidate) => candidate.id === challenge.provider) ?? challenge.providers[0],
    );
    const others = $derived(challenge.providers.filter((candidate) => candidate.id !== provider?.id));
    const send = (answer: ChallengeAnswer) => onSend(answer, () => void attempt++);

    function sendForm(event: SubmitEvent & { currentTarget: HTMLFormElement }) {
        event.preventDefault();
        if (!form.processing) send(Object.fromEntries(new FormData(event.currentTarget)) as ChallengeAnswer);
    }
</script>

{#if !recovery && provider?.input.type === 'passkey'}
    <PasskeyAnswer
        options={challenge.passkeyOptions}
        error={form.errors.code}
        processing={form.processing}
        onAnswer={(code) => send({ provider: provider.id, code })}
    />
{:else}
    <form novalidate onsubmit={sendForm}>
        <FieldGroup>
            {#if provider}<input type="hidden" name="provider" value={provider.id} />{/if}
            {#key `${provider?.id}-${attempt}`}
                {#if !recovery && provider?.input.type === 'code'}
                    <CodeField length={provider.input.length} error={form.errors.code} disabled={form.processing} />
                {:else if withPassword && !recovery}
                    <PasswordField error={form.errors.password} disabled={form.processing} />
                {:else}
                    <RecoveryCodeField error={form.errors.recovery_code} disabled={form.processing} />
                {/if}
            {/key}
            <SubmitButton pending={form.processing} class="w-full">{submit}</SubmitButton>
        </FieldGroup>
    </form>
{/if}
<ChallengeLinks
    onResend={challenge.resendUrl && provider ? () => onResend(provider.id) : undefined}
    hasRecovery={challenge.hasRecovery}
    bind:recovery
/>
<OtherMethods url={challenge.url} providers={others} onLeave={() => (recovery = false)} {onChoose} />
