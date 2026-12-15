import { translator, type AuthConfirmPasswordProps, type MessageKey, type SharedProps } from '@halogenhq/core';
import { getPasskey, isPasskeySupported } from '@halogenhq/core/multi-factor-authentication';
import { Form, Link, router } from '@inertiajs/react';
import { useState } from 'react';
import { CodeField } from '@/components/multi-factor-authentication';
import { AuthLink, AuthLinkButton } from '@/components/auth-link';
import { SubmitButton } from '@/components/submit-button';
import { Button } from '@/components/ui/button';
import { Field, FieldError, FieldGroup, FieldLabel, FieldSeparator } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { toast } from '@/lib/toast';
import type { LayoutProps } from '@/types';
import { controlSurface, fieldSurface } from '@/components/fields/control-state';

type Props = AuthConfirmPasswordProps;

/** What the page asks of each built-in second factor; a host's provider gets the general wording. */
const DESCRIPTIONS: Record<string, MessageKey> = {
    app: 'auth.multi_factor.challenge.app',
    email: 'auth.multi_factor.challenge.email',
    passkey: 'auth.multi_factor.challenge.passkey',
};

/**
 * Where a logged-in user confirms it's them before an action that requires it: their password, or the code or passkey
 * of the second factor they chose when they turned one on, with a way to switch between those and to have a new code
 * mailed. Once it passes, the server returns to the page the action ran from; "Cancel" goes back there without it.
 */
export default function ConfirmPassword({
    url,
    providers,
    provider: current,
    resendUrl,
    passkeyOptions,
    cancelUrl,
}: Props) {
    const t = useTranslator();
    const provider = providers.find((candidate) => candidate.id === current) ?? providers[0];
    const others = providers.filter((candidate) => candidate.id !== provider?.id);

    return (
        <div className="flex flex-col gap-6">
            {provider?.input.type === 'passkey' ? (
                <PasskeyConfirmation url={url} provider={provider.id} options={passkeyOptions} />
            ) : (
                <Form action={url} method="post" resetOnError onSuccess={() => router.flushAll()}>
                    {({ errors, processing }) => (
                        <FieldGroup>
                            {provider?.input.type === 'code' ? (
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
            {resendUrl && (
                <AuthLinkButton
                    onClick={() => router.post(resendUrl, {}, { preserveScroll: true, preserveState: true })}
                >
                    {t('auth.multi_factor.challenge.resend')}
                </AuthLinkButton>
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

/** The button that asks the browser for one of the user's passkeys with the page's options, and posts its answer. */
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

ConfirmPassword.layout = (props: Props & SharedProps): LayoutProps => {
    const t = translator(props);
    const provider = props.provider;
    const description =
        provider == null
            ? 'auth.password_confirmation.description'
            : Object.hasOwn(DESCRIPTIONS, provider)
              ? DESCRIPTIONS[provider]
              : 'auth.multi_factor.challenge.code';
    return { title: t('auth.password_confirmation.title'), description: t(description) };
};
