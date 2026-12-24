import { translator, type AuthMultiFactorChallengeProps, type MessageKey, type SharedProps } from '@halogenhq/core';
import { getPasskey, isPasskeySupported } from '@halogenhq/core/multi-factor-authentication';
import { Form, router, usePage } from '@inertiajs/react';
import { useState } from 'react';
import { CodeField, RecoveryCodeField, useRecoveryCode } from '@/components/multi-factor/code-fields';
import { OtherMethods } from '@/components/multi-factor/other-methods';
import { AUTH_LINKS, AuthLink, AuthLinkButton } from '@/components/auth-link';
import { SubmitButton } from '@/components/submit-button';
import { FieldDescription, FieldError, FieldGroup } from '@/components/ui/field';
import AuthLayout from '@/layouts/auth-layout';
import { useTranslator } from '@/lib/i18n';
import type { PageLayout } from '@/types';

type Props = AuthMultiFactorChallengeProps;

// Of each built-in provider. A passkey needs none, and a host's provider gets the general wording.
const DESCRIPTIONS: Record<string, MessageKey | undefined> = {
    app: 'auth.multi_factor.challenge.app',
    email: 'auth.multi_factor.challenge.email',
    passkey: undefined,
};

// The second step of a login, or of a session that logged in elsewhere. The way out leads back to the login, or logs
// the session out.
export default function MultiFactorChallenge(props: Props) {
    const { providers, provider: current, url, resendUrl, passkeyOptions, hasRecovery, isLoggedIn, loginUrl } = props;
    const { panel } = usePage().props;
    const t = useTranslator();
    const [recovery, setRecovery] = useRecoveryCode();
    const provider = providers.find((candidate) => candidate.id === current) ?? providers[0];
    const others = providers.filter((candidate) => candidate.id !== provider?.id);

    return (
        <>
            {recovery || provider?.input.type !== 'passkey' ? (
                <Form action={url} method="post" noValidate resetOnError onSuccess={() => router.flushAll()}>
                    {({ errors, processing }) => (
                        <FieldGroup>
                            <input type="hidden" name="provider" value={provider?.id ?? ''} />
                            {recovery || !provider || provider.input.type !== 'code' ? (
                                <RecoveryCodeField error={errors.recovery_code} disabled={processing} />
                            ) : (
                                <CodeField length={provider.input.length} error={errors.code} disabled={processing} />
                            )}
                            <SubmitButton pending={processing} className="w-full">
                                {t('auth.multi_factor.challenge.verify')}
                            </SubmitButton>
                        </FieldGroup>
                    )}
                </Form>
            ) : (
                <PasskeyChallenge url={url} provider={provider.id} options={passkeyOptions} />
            )}
            {((!recovery && resendUrl) || hasRecovery) && (
                <div className={AUTH_LINKS}>
                    {!recovery && resendUrl && (
                        <AuthLinkButton
                            onClick={() => router.post(resendUrl, {}, { preserveScroll: true, preserveState: true })}
                        >
                            {t('auth.multi_factor.challenge.resend')}
                        </AuthLinkButton>
                    )}
                    {hasRecovery && (
                        <AuthLinkButton onClick={() => setRecovery(!recovery)}>
                            {t(
                                recovery
                                    ? 'auth.multi_factor.challenge.use_code'
                                    : 'auth.multi_factor.challenge.use_recovery_code',
                            )}
                        </AuthLinkButton>
                    )}
                </div>
            )}
            <OtherMethods url={url} providers={others} onChoose={() => setRecovery(false)} />
            {isLoggedIn ? (
                <AuthLinkButton
                    onClick={() => router.post(`${panel.path}/logout`, {}, { onSuccess: () => router.flushAll() })}
                >
                    {t('layout.user_menu.logout')}
                </AuthLinkButton>
            ) : (
                <AuthLink href={loginUrl}>{t('auth.multi_factor.challenge.back')}</AuthLink>
            )}
        </>
    );
}

// Sends the passkey's answer as the challenge's code.
function PasskeyChallenge({ url, provider, options }: { url: string; provider: string; options: unknown }) {
    const t = useTranslator();
    const [pending, setPending] = useState(false);
    const [error, setError] = useState<string>();
    const supported = isPasskeySupported() && !!options;

    const confirm = async () => {
        setError(undefined);
        setPending(true);
        const code = await getPasskey(options as Parameters<typeof getPasskey>[0]);
        if (!code) {
            setError(t('auth.multi_factor.passkey.failed'));
            setPending(false);
            return;
        }
        router.post(
            url,
            { provider, code },
            {
                preserveState: true,
                onSuccess: () => router.flushAll(),
                onError: (errors) => setError(errors.code),
                onFinish: () => setPending(false),
            },
        );
    };

    return (
        <FieldGroup>
            {supported ? (
                <SubmitButton pending={pending} className="w-full" onClick={() => void confirm()}>
                    {t('auth.multi_factor.challenge.use_passkey')}
                </SubmitButton>
            ) : (
                <FieldDescription className="text-center">
                    {t('auth.multi_factor.passkey.unsupported')}
                </FieldDescription>
            )}
            <FieldError>{error}</FieldError>
        </FieldGroup>
    );
}

MultiFactorChallenge.layout = (props: Props & SharedProps): PageLayout => {
    const t = translator(props);
    const description = Object.hasOwn(DESCRIPTIONS, props.provider)
        ? DESCRIPTIONS[props.provider]
        : 'auth.multi_factor.challenge.code';
    return [AuthLayout, { title: t('auth.multi_factor.challenge.title'), description: description && t(description) }];
};
