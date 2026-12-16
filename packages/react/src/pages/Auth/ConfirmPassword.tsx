import {
    colorClass,
    translator,
    type AuthConfirmPasswordProps,
    type MessageKey,
    type SharedProps,
} from '@halogenhq/core';
import { getPasskey, isPasskeySupported } from '@halogenhq/core/multi-factor-authentication';
import { Form, Link, router, usePage } from '@inertiajs/react';
import { useState } from 'react';
import { CodeField, RecoveryCodeField } from '@/components/multi-factor-authentication';
import { AuthLink, AuthLinkButton } from '@/components/auth-link';
import { SubmitButton } from '@/components/submit-button';
import { Button } from '@/components/ui/button';
import { Field, FieldError, FieldGroup, FieldLabel, FieldSeparator } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import AuthLayout from '@/layouts/auth-layout';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { toast } from '@/lib/toast';
import type { PageLayout } from '@/types';
import { controlSurface, fieldSurface } from '@/components/fields/control-state';

type Props = AuthConfirmPasswordProps;

// Of each built-in second factor. A host's provider gets the general wording.
const DESCRIPTIONS: Record<string, MessageKey> = {
    app: 'auth.multi_factor.challenge.app',
    email: 'auth.multi_factor.challenge.email',
    passkey: 'auth.multi_factor.challenge.passkey',
};

// A logged-in user confirms it's them before an action that requires it. The server then returns to the page that the
// action ran from, as "Cancel" does. A user with neither a password nor a second factor logs in again instead.
export default function ConfirmPassword({
    url,
    providers,
    provider: current,
    hasPassword,
    hasRecovery,
    resendUrl,
    passkeyOptions,
    cancelUrl,
}: Props) {
    const { panel } = usePage().props;
    const t = useTranslator();
    const [recovery, setRecovery] = useState(false);
    const provider = providers.find((candidate) => candidate.id === current) ?? providers[0];
    const others = providers.filter((candidate) => candidate.id !== provider?.id);

    return (
        <div className="flex flex-col gap-6">
            {!provider && !hasPassword ? (
                <Button
                    className={cn('h-control w-full', colorClass('primary', 'solid'))}
                    onClick={() => router.post(`${panel.path}/logout`, {}, { onSuccess: () => router.flushAll() })}
                >
                    {t('auth.password_confirmation.log_in_again')}
                </Button>
            ) : !recovery && provider?.input.type === 'passkey' ? (
                <PasskeyConfirmation url={url} provider={provider.id} options={passkeyOptions} />
            ) : (
                <Form action={url} method="post" resetOnError onSuccess={() => router.flushAll()}>
                    {({ errors, processing }) => (
                        <FieldGroup>
                            {recovery ? (
                                <>
                                    <p className="text-sm text-muted-foreground">
                                        {t('auth.multi_factor.challenge.recovery')}
                                    </p>
                                    <RecoveryCodeField error={errors.recovery_code} disabled={processing} />
                                </>
                            ) : provider?.input.type === 'code' ? (
                                <>
                                    <input type="hidden" name="provider" value={provider.id} />
                                    <CodeField
                                        length={provider.input.length}
                                        error={errors.code}
                                        disabled={processing}
                                    />
                                </>
                            ) : (
                                <Field data-invalid={!!errors.password}>
                                    <FieldLabel htmlFor="confirm-password">
                                        {t('auth.password_confirmation.fields.password')}
                                    </FieldLabel>
                                    <Input
                                        id="confirm-password"
                                        name="password"
                                        type="password"
                                        autoComplete="current-password"
                                        autoFocus
                                        required
                                        disabled={processing}
                                        aria-invalid={!!errors.password}
                                        className={fieldSurface}
                                    />
                                    <FieldError>{errors.password}</FieldError>
                                </Field>
                            )}
                            <SubmitButton pending={processing} className="w-full">
                                {t('auth.password_confirmation.action')}
                            </SubmitButton>
                        </FieldGroup>
                    )}
                </Form>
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
            <AuthLink href={cancelUrl}>{t('actions.cancel')}</AuthLink>
        </div>
    );
}

function PasskeyConfirmation({ url, provider, options }: { url: string; provider: string; options: unknown }) {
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

ConfirmPassword.layout = (props: Props & SharedProps): PageLayout => {
    const t = translator(props);
    const provider = props.provider;
    const description =
        provider == null
            ? props.hasPassword
                ? 'auth.password_confirmation.description'
                : 'auth.password_confirmation.no_password'
            : Object.hasOwn(DESCRIPTIONS, provider)
              ? DESCRIPTIONS[provider]
              : 'auth.multi_factor.challenge.code';
    return [AuthLayout, { title: t('auth.password_confirmation.title'), description: t(description) }];
};
