import type { PasswordConfirmation } from '@halogenhq/core';
import { getPasskey, isPasskeySupported } from '@halogenhq/core/multi-factor-authentication';
import { router, useForm } from '@inertiajs/react';
import { Fragment, useId, useState, type FormEvent, type ReactNode } from 'react';
import { AUTH_LINKS, AuthLinkButton } from '@/components/auth-link';
import { CodeField, RecoveryCodeField } from '@/components/multi-factor/code-fields';
import { OtherMethods } from '@/components/multi-factor/other-methods';
import { SubmitButton } from '@/components/submit-button';
import { Field, FieldDescription, FieldError, FieldGroup, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { cn } from '@/lib/cn';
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
    // The dialog's, around the button that answers. It has none for a passkey that the browser can't use.
    footer?: (button: ReactNode) => ReactNode;
    // Shows another of the user's factors in the dialog, in place of a visit to its page.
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
    footer,
    onChoose = () => {},
}: Props) {
    const { url, providers, resendUrl, passkeyOptions, hasRecovery } = challenge;
    const { errors, processing } = form;
    const t = useTranslator();
    const id = useId();
    // A wrong answer empties the field, which takes the focus again.
    const [attempt, setAttempt] = useState(0);
    const provider = providers.find((candidate) => candidate.id === challenge.provider) ?? providers[0];
    const others = providers.filter((candidate) => candidate.id !== provider?.id);
    const send = (answer: ChallengeAnswer) => form.send(answer, () => setAttempt((count) => count + 1));
    const passkey = usePasskey(passkeyOptions, (code) => send({ provider: provider?.id, code }));
    const takesPasskey = !recovery && provider?.input.type === 'passkey';
    const show = (next: boolean) => {
        passkey.clear();
        onRecovery(next);
    };
    const field =
        !recovery && provider?.input.type === 'code' ? (
            <CodeField length={provider.input.length} error={errors.code} disabled={processing} />
        ) : withPassword && !recovery ? (
            <PasswordField error={errors.password} disabled={processing} />
        ) : (
            <RecoveryCodeField error={errors.recovery_code} disabled={processing} />
        );
    const width = footer ? undefined : 'w-full';
    const button = !takesPasskey ? (
        <SubmitButton form={id} pending={processing} className={width}>
            {submit}
        </SubmitButton>
    ) : passkey.isSupported ? (
        <SubmitButton
            type="button"
            pending={passkey.signing || processing}
            className={width}
            onClick={() => void passkey.sign()}
        >
            {t('auth.multi_factor.challenge.use_passkey')}
        </SubmitButton>
    ) : null;
    const start = footer && 'self-start';

    return (
        <>
            {takesPasskey ? (
                <FieldGroup>
                    {!footer && button}
                    {!passkey.isSupported && (
                        <FieldDescription className={cn(!footer && 'text-center')}>
                            {t('auth.multi_factor.passkey.unsupported')}
                        </FieldDescription>
                    )}
                    <FieldError>
                        {passkey.failed ? t('auth.multi_factor.passkey.failed') : !passkey.signing && errors.code}
                    </FieldError>
                </FieldGroup>
            ) : (
                <form
                    id={id}
                    noValidate
                    onSubmit={(event: FormEvent<HTMLFormElement>) => {
                        event.preventDefault();
                        if (!processing) send(Object.fromEntries(new FormData(event.currentTarget)) as ChallengeAnswer);
                    }}
                >
                    <FieldGroup>
                        {provider && <input type="hidden" name="provider" value={provider.id} />}
                        <Fragment key={`${provider?.id}-${attempt}`}>{field}</Fragment>
                        {!footer && button}
                    </FieldGroup>
                </form>
            )}
            {((!recovery && resendUrl) || hasRecovery) && (
                <div className={cn(AUTH_LINKS, footer && 'items-start')}>
                    {!recovery && resendUrl && provider && (
                        <AuthLinkButton className={start} onClick={() => onResend(provider.id)}>
                            {t('auth.multi_factor.challenge.resend')}
                        </AuthLinkButton>
                    )}
                    {hasRecovery && (
                        <AuthLinkButton className={start} onClick={() => show(!recovery)}>
                            {t(
                                recovery
                                    ? 'auth.multi_factor.challenge.use_code'
                                    : 'auth.multi_factor.challenge.use_recovery_code',
                            )}
                        </AuthLinkButton>
                    )}
                </div>
            )}
            {footer ? (
                <MethodLinks
                    providers={others}
                    onChoose={(other) => {
                        show(false);
                        onChoose(other);
                    }}
                />
            ) : (
                <OtherMethods url={url} providers={others} onChoose={() => show(false)} />
            )}
            {footer?.(button)}
        </>
    );
}

function MethodLinks({
    providers,
    onChoose,
}: Pick<PasswordConfirmation, 'providers'> & { onChoose: (id: string) => void }) {
    const t = useTranslator();
    const id = useId();
    if (providers.length === 0) return null;
    return (
        <nav aria-labelledby={id} className={cn(AUTH_LINKS, 'items-start')}>
            <p id={id} className="text-sm text-muted-foreground">
                {t('auth.multi_factor.challenge.methods')}
            </p>
            {providers.map((provider) => (
                <AuthLinkButton key={provider.id} className="self-start" onClick={() => onChoose(provider.id)}>
                    {provider.label}
                </AuthLinkButton>
            ))}
        </nav>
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

// The passkey's answer is the challenge's code.
function usePasskey(options: unknown, onAnswer: (code: string) => void) {
    const [signing, setSigning] = useState(false);
    const [failed, setFailed] = useState(false);
    return {
        isSupported: isPasskeySupported() && !!options,
        signing,
        failed,
        clear: () => setFailed(false),
        sign: async () => {
            setFailed(false);
            setSigning(true);
            const code = await getPasskey(options as Parameters<typeof getPasskey>[0]);
            setSigning(false);
            if (code) onAnswer(code);
            else setFailed(true);
        },
    };
}
