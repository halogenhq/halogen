import type { PasswordConfirmation } from '@halogenhq/core';
import { getPasskey, isPasskeySupported } from '@halogenhq/core/multi-factor-authentication';
import { router, useForm } from '@inertiajs/react';
import { Fragment, useState, type FormEvent } from 'react';
import { AUTH_LINKS, AuthLinkButton } from '@/components/auth-link';
import { CodeField, RecoveryCodeField } from '@/components/multi-factor/code-fields';
import { OtherMethods } from '@/components/multi-factor/other-methods';
import { SubmitButton } from '@/components/submit-button';
import { Field, FieldDescription, FieldError, FieldGroup, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { useTranslator } from '@/lib/i18n';

export type ChallengeAnswer = { password?: string; provider?: string; code?: string; recovery_code?: string };

export type ChallengeForm = {
    errors: ChallengeAnswer;
    processing: boolean;
    send: (answer: ChallengeAnswer, onError: () => void) => void;
};

type Props = {
    challenge: Pick<
        PasswordConfirmation,
        'url' | 'providers' | 'provider' | 'resendUrl' | 'passkeyOptions' | 'hasRecovery'
    >;
    form: ChallengeForm;
    submit: string;
    // Whether the answer is a recovery code, in place of the factor's.
    recovery: boolean;
    onRecovery: (recovery: boolean) => void;
    // Whether a user without a second factor answers with their password.
    withPassword?: boolean;
    onResend: (provider: string) => void;
    // Shows another of the user's factors where the challenge is, in place of a visit to its page.
    onChoose?: (provider: string) => void;
};

// What the user answers to prove who they are: at the login, on the confirm page and in the dialog over an action.
export function Challenge({
    challenge,
    form,
    submit,
    recovery,
    onRecovery,
    withPassword = false,
    onResend,
    onChoose,
}: Props) {
    const { url, providers, resendUrl, passkeyOptions, hasRecovery } = challenge;
    const { errors, processing } = form;
    const t = useTranslator();
    // A wrong answer empties the field, which takes the focus again.
    const [attempt, setAttempt] = useState(0);
    const provider = providers.find((candidate) => candidate.id === challenge.provider) ?? providers[0];
    const others = providers.filter((candidate) => candidate.id !== provider?.id);
    const send = (answer: ChallengeAnswer) => form.send(answer, () => setAttempt((count) => count + 1));
    const field =
        !recovery && provider?.input.type === 'code' ? (
            <CodeField length={provider.input.length} error={errors.code} disabled={processing} />
        ) : withPassword && !recovery ? (
            <PasswordField error={errors.password} disabled={processing} />
        ) : (
            <RecoveryCodeField error={errors.recovery_code} disabled={processing} />
        );

    return (
        <>
            {!recovery && provider?.input.type === 'passkey' ? (
                <PasskeyAnswer
                    options={passkeyOptions}
                    error={errors.code}
                    processing={processing}
                    onAnswer={(code) => send({ provider: provider.id, code })}
                />
            ) : (
                <form
                    noValidate
                    onSubmit={(event: FormEvent<HTMLFormElement>) => {
                        event.preventDefault();
                        if (!processing) send(Object.fromEntries(new FormData(event.currentTarget)) as ChallengeAnswer);
                    }}
                >
                    <FieldGroup>
                        {provider && <input type="hidden" name="provider" value={provider.id} />}
                        <Fragment key={`${provider?.id}-${attempt}`}>{field}</Fragment>
                        <SubmitButton pending={processing} className="w-full">
                            {submit}
                        </SubmitButton>
                    </FieldGroup>
                </form>
            )}
            {((!recovery && resendUrl) || hasRecovery) && (
                <div className={AUTH_LINKS}>
                    {!recovery && resendUrl && provider && (
                        <AuthLinkButton onClick={() => onResend(provider.id)}>
                            {t('auth.multi_factor.challenge.resend')}
                        </AuthLinkButton>
                    )}
                    {hasRecovery && (
                        <AuthLinkButton onClick={() => onRecovery(!recovery)}>
                            {t(
                                recovery
                                    ? 'auth.multi_factor.challenge.use_code'
                                    : 'auth.multi_factor.challenge.use_recovery_code',
                            )}
                        </AuthLinkButton>
                    )}
                </div>
            )}
            <OtherMethods url={url} providers={others} onLeave={() => onRecovery(false)} onChoose={onChoose} />
        </>
    );
}

// The answers of a page, which a right one leaves.
export function useChallengeVisit(url: string): ChallengeForm {
    const { errors, processing, transform, post } = useForm<ChallengeAnswer>({});
    return {
        errors,
        processing,
        send: (answer, onError) => {
            transform(() => answer);
            post(url, { onSuccess: () => router.flushAll(), onError });
        },
    };
}

export function resendCode(url: string | null | undefined, provider: string) {
    if (url) router.post(url, { provider }, { preserveScroll: true, preserveState: true });
}

function PasswordField({ error, disabled }: { error?: string; disabled: boolean }) {
    const t = useTranslator();
    return (
        <Field data-invalid={!!error}>
            <FieldLabel htmlFor="confirm-password">{t('auth.password_confirmation.fields.password')}</FieldLabel>
            <Input
                id="confirm-password"
                name="password"
                type="password"
                autoComplete="current-password"
                autoFocus
                required
                disabled={disabled}
                aria-invalid={!!error}
            />
            <FieldError>{error}</FieldError>
        </Field>
    );
}

type PasskeyProps = { options: unknown; error?: string; processing: boolean; onAnswer: (code: string) => void };

function PasskeyAnswer({ options, error, processing, onAnswer }: PasskeyProps) {
    const t = useTranslator();
    const [signing, setSigning] = useState(false);
    const [failed, setFailed] = useState(false);

    const sign = async () => {
        setFailed(false);
        setSigning(true);
        const code = await getPasskey(options as Parameters<typeof getPasskey>[0]);
        setSigning(false);
        if (code) onAnswer(code);
        else setFailed(true);
    };

    return (
        <FieldGroup>
            {isPasskeySupported() && !!options ? (
                <SubmitButton
                    type="button"
                    pending={signing || processing}
                    className="w-full"
                    onClick={() => void sign()}
                >
                    {t('auth.multi_factor.challenge.use_passkey')}
                </SubmitButton>
            ) : (
                <FieldDescription className="text-center">
                    {t('auth.multi_factor.passkey.unsupported')}
                </FieldDescription>
            )}
            <FieldError>{failed ? t('auth.multi_factor.passkey.failed') : !signing && error}</FieldError>
        </FieldGroup>
    );
}
