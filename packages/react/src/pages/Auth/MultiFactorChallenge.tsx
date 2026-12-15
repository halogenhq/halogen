import { translator, type AuthMultiFactorChallengeProps, type MessageKey, type SharedProps } from '@halogenhq/core';
import { getPasskey, isPasskeySupported } from '@halogenhq/core/multi-factor-authentication';
import { Form, Link, router, usePage } from '@inertiajs/react';
import { useState } from 'react';
import { controlSurface } from '@/components/fields/control-state';
import { CodeField, RecoveryCodeField } from '@/components/multi-factor-authentication';
import { AuthLink, AuthLinkButton } from '@/components/auth-link';
import { SubmitButton } from '@/components/submit-button';
import { Button } from '@/components/ui/button';
import { FieldError, FieldGroup, FieldSeparator } from '@/components/ui/field';
import AuthLayout from '@/layouts/auth-layout';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { toast } from '@/lib/toast';
import type { PageLayout } from '@/types';

type Props = AuthMultiFactorChallengeProps;

// Of each built-in provider. A host's provider gets the general wording.
const DESCRIPTIONS: Record<string, MessageKey> = {
    app: 'auth.multi_factor.challenge.app',
    email: 'auth.multi_factor.challenge.email',
    passkey: 'auth.multi_factor.challenge.passkey',
};

// The second step of a login, or of a session that logged in elsewhere. The way out leads back to the login, or logs
// the session out.
export default function MultiFactorChallenge(props: Props) {
    const { providers, provider: current, url, resendUrl, passkeyOptions, hasRecovery, isLoggedIn, loginUrl } = props;
    const { panel } = usePage().props;
    const t = useTranslator();
    const [recovery, setRecovery] = useState(false);
    const provider = providers.find((candidate) => candidate.id === current) ?? providers[0];
    const others = providers.filter((candidate) => candidate.id !== provider?.id);

    return (
        <div className="flex flex-col gap-6">
            {recovery || provider?.input.type !== 'passkey' ? (
                <Form action={url} method="post" resetOnError onSuccess={() => router.flushAll()}>
                    {({ errors, processing }) => (
                        <FieldGroup>
                            <input type="hidden" name="provider" value={provider?.id ?? ''} />
                            {recovery || !provider || provider.input.type !== 'code' ? (
                                <>
                                    <p className="text-sm text-muted-foreground">
                                        {t('auth.multi_factor.challenge.recovery')}
                                    </p>
                                    <RecoveryCodeField error={errors.recovery_code} disabled={processing} />
                                </>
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
                <div className="flex flex-col items-center gap-2">
                    {!recovery && resendUrl && (
                        <AuthLinkButton
                            onClick={() => router.post(resendUrl, {}, { preserveScroll: true, preserveState: true })}
                        >
                            {t('auth.multi_factor.challenge.resend')}
                        </AuthLinkButton>
                    )}
                    {hasRecovery && (
                        <AuthLinkButton onClick={() => setRecovery((shown) => !shown)}>
                            {t(
                                recovery
                                    ? 'auth.multi_factor.challenge.use_code'
                                    : 'auth.multi_factor.challenge.use_recovery_code',
                            )}
                        </AuthLinkButton>
                    )}
                </div>
            )}
            {others.length > 0 && (
                <nav aria-label={t('auth.multi_factor.challenge.methods')} className="flex flex-col gap-2">
                    <FieldSeparator>{t('auth.multi_factor.challenge.methods')}</FieldSeparator>
                    {others.map((other) => (
                        <Button
                            key={other.id}
                            variant="outline"
                            className={cn('h-control', controlSurface)}
                            render={<Link href={`${url}?${new URLSearchParams({ provider: other.id })}`} replace />}
                            onClick={() => setRecovery(false)}
                        >
                            {other.label}
                        </Button>
                    ))}
                </nav>
            )}
            {isLoggedIn ? (
                <AuthLinkButton
                    onClick={() => router.post(`${panel.path}/logout`, {}, { onSuccess: () => router.flushAll() })}
                >
                    {t('layout.user_menu.logout')}
                </AuthLinkButton>
            ) : (
                <AuthLink href={loginUrl}>{t('auth.multi_factor.challenge.back')}</AuthLink>
            )}
        </div>
    );
}

// Sends the passkey's answer as the challenge's code.
function PasskeyChallenge({ url, provider, options }: { url: string; provider: string; options: unknown }) {
    const t = useTranslator();
    const [pending, setPending] = useState(false);
    const [error, setError] = useState<string>();
    const supported = isPasskeySupported() && !!options;

    const confirm = async () => {
        setPending(true);
        const code = await getPasskey(options as Parameters<typeof getPasskey>[0]);
        if (!code) {
            void toast({ status: 'danger', title: t('auth.multi_factor.passkey.failed') });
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
                <p className="text-center text-sm text-muted-foreground">
                    {t('auth.multi_factor.passkey.unsupported')}
                </p>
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
    return [AuthLayout, { title: t('auth.multi_factor.challenge.title'), description: t(description) }];
};
