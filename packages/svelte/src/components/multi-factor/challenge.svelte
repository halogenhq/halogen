<script module lang="ts">
    import type { PasswordConfirmation } from '@halogenhq/core';
    import type { Snippet } from 'svelte';
    import type { ChallengeAnswer, SendAnswer } from '@/components/multi-factor/challenge-answer.svelte';
    import type { ButtonProps } from '@/components/patterns/button';

    // The button that answers, which the page draws under the field and the dialog in its footer.
    export type ChallengeButton = { label: string; props: ButtonProps };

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
        // The dialog's, around the button that answers. It has none for a passkey that the browser can't use.
        footer?: Snippet<[ChallengeButton | undefined]>;
        // Shows another of the user's factors in the dialog, in place of a visit to its page.
        onChoose?: (provider: string) => void;
    };
</script>

<script lang="ts">
    import ChallengeLinks from '@/components/multi-factor/challenge-links.svelte';
    import CodeField from '@/components/multi-factor/code-field.svelte';
    import MethodLinks from '@/components/multi-factor/method-links.svelte';
    import OtherMethods from '@/components/multi-factor/other-methods.svelte';
    import PasswordField from '@/components/multi-factor/password-field.svelte';
    import RecoveryCodeField from '@/components/multi-factor/recovery-code-field.svelte';
    import { usePasskey } from '@/components/multi-factor/use-passkey.svelte';
    import SubmitButton from '@/components/submit-button.svelte';
    import { FieldDescription, FieldError, FieldGroup } from '@/components/ui/field';
    import { useTranslator } from '@/lib/i18n';

    // What the user answers to prove who they are: at the login, on the confirm page and in the dialog over an action.
    let {
        challenge,
        form,
        submit,
        recovery = $bindable(),
        withPassword = false,
        onSend,
        onResend,
        footer,
        onChoose,
    }: ChallengeProps = $props();
    const t = useTranslator();
    const id = $props.id();
    // A wrong answer empties the field, which takes the focus again.
    let attempt = $state(0);
    const provider = $derived(
        challenge.providers.find((candidate) => candidate.id === challenge.provider) ?? challenge.providers[0],
    );
    const others = $derived(challenge.providers.filter((candidate) => candidate.id !== provider?.id));
    const send = (answer: ChallengeAnswer) => onSend(answer, () => void attempt++);
    const passkey = usePasskey(
        () => challenge.passkeyOptions,
        (code) => send({ provider: provider?.id, code }),
    );
    const takesPasskey = $derived(!recovery && provider?.input.type === 'passkey');
    const passkeyError = $derived(
        passkey.failed ? t('auth.multi_factor.passkey.failed') : passkey.signing ? undefined : form.errors.code,
    );
    const button = $derived.by((): ChallengeButton | undefined => {
        if (!takesPasskey) return { label: submit, props: { form: id, pending: form.processing } };
        if (!passkey.isSupported) return undefined;
        const props: ButtonProps = {
            type: 'button',
            pending: passkey.signing || form.processing,
            onclick: () => void passkey.sign(),
        };
        return { label: t('auth.multi_factor.challenge.use_passkey'), props };
    });

    function sendForm(event: SubmitEvent & { currentTarget: HTMLFormElement }) {
        event.preventDefault();
        if (!form.processing) send(Object.fromEntries(new FormData(event.currentTarget)) as ChallengeAnswer);
    }
    function show(next: boolean) {
        passkey.clear();
        recovery = next;
    }
</script>

{#snippet pageButton()}
    {#if button && !footer}<SubmitButton {...button.props} class="w-full">{button.label}</SubmitButton>{/if}
{/snippet}

{#if takesPasskey}
    <FieldGroup>
        {@render pageButton()}
        {#if !passkey.isSupported}
            <FieldDescription class={footer ? undefined : 'text-center'}>
                {t('auth.multi_factor.passkey.unsupported')}
            </FieldDescription>
        {/if}
        {#if passkeyError}<FieldError>{passkeyError}</FieldError>{/if}
    </FieldGroup>
{:else}
    <form {id} novalidate onsubmit={sendForm}>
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
            {@render pageButton()}
        </FieldGroup>
    </form>
{/if}
<ChallengeLinks
    onResend={challenge.resendUrl && provider ? () => onResend(provider.id) : undefined}
    hasRecovery={challenge.hasRecovery}
    inDialog={!!footer}
    bind:recovery={() => recovery, show}
/>
{#if footer}
    <MethodLinks
        providers={others}
        onChoose={(other) => {
            show(false);
            onChoose?.(other);
        }}
    />
    {@render footer(button)}
{:else}
    <OtherMethods url={challenge.url} providers={others} onChoose={() => show(false)} />
{/if}
