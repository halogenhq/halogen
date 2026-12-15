import { frameDraft, loginLabel, translator, type SharedProps, type AuthLoginProps } from '@halogenhq/core';
import { Link, router, usePage } from '@inertiajs/react';
import { useLayoutEffect, useState } from 'react';
import { controlSurface } from '@/components/fields/control-state';
import { FormRenderer } from '@/components/form/form-renderer';
import { Icon } from '@/components/icon';
import { RenderHook } from '@/components/render-hook';
import { AUTH_LINK, AuthLink } from '@/components/auth-link';
import { SubmitButton } from '@/components/submit-button';
import { Button } from '@/components/ui/button';
import { FieldGroup, FieldSeparator } from '@/components/ui/field';
import { useFormStore } from '@/hooks/use-form-store';
import AuthLayout from '@/layouts/auth-layout';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import type { PageLayout } from '@/types';

type Props = AuthLoginProps;

// The plain login form that the page draws before the bundle runs, which posts without it.
const FRAME = 'form[data-halogen-login]';

// `undefined` once the page no longer shows the plain form.
function readFrame(loginField: string) {
    const frame = document.querySelector<HTMLFormElement>(FRAME);
    if (!frame) return undefined;
    const active = document.activeElement;
    const focused = active instanceof HTMLInputElement && frame.contains(active) ? active.name : undefined;
    return { draft: frameDraft(new FormData(frame), loginField), focused };
}

// This form takes the plain form's place: it starts from what the user typed there, takes the focus of the field they
// were in and removes it. A button of the panel's social login is a plain link, since the redirect leaves the
// application.
export default function Login({ form, url, requestPasswordResetUrl, registrationUrl, socialProviders = [] }: Props) {
    const t = useTranslator();
    const { panel } = usePage().props;
    const [frame] = useState(() => readFrame(panel.loginField));
    const store = useFormStore({ components: form.components, operation: 'create', draft: frame?.draft });

    useLayoutEffect(() => {
        document.querySelector(FRAME)?.closest('[data-halogen-shell]')?.remove();
    }, []);

    return (
        <>
            <RenderHook hook="loginFormBefore" />
            <form
                noValidate
                onSubmit={(event) => {
                    event.preventDefault();
                    store.submit('post', url, { onSuccess: () => router.flushAll() });
                }}
            >
                <FieldGroup>
                    <FormRenderer store={store} resourceUrl={url} columns={form.columns} autofocus={frame?.focused} />
                    <SubmitButton pending={store.processing} className="w-full">
                        {t('auth.login.actions.login')}
                    </SubmitButton>
                    {requestPasswordResetUrl && (
                        <AuthLink href={requestPasswordResetUrl}>{t('auth.login.forgot_password')}</AuthLink>
                    )}
                </FieldGroup>
            </form>
            {socialProviders.length > 0 && (
                <div className="flex flex-col gap-2">
                    <FieldSeparator>{t('auth.login.or')}</FieldSeparator>
                    {socialProviders.map((provider) => (
                        <Button
                            key={provider.name}
                            variant="outline"
                            className={cn('h-control', controlSurface)}
                            render={<a href={provider.url} />}
                        >
                            {provider.icon && <Icon name={provider.icon} />}
                            {t('auth.login.continue_with', { provider: provider.label })}
                        </Button>
                    ))}
                </div>
            )}
            {registrationUrl && (
                <p className="text-center text-sm text-muted-foreground">
                    {t('auth.login.no_account')}{' '}
                    <Link href={registrationUrl} className={AUTH_LINK}>
                        {t('auth.login.sign_up')}
                    </Link>
                </p>
            )}
            <RenderHook hook="loginFormAfter" />
        </>
    );
}

Login.layout = (props: SharedProps): PageLayout => {
    const t = translator(props);
    return [
        AuthLayout,
        {
            title: t('auth.login.title'),
            description: t('auth.login.description', { login: loginLabel(props.panel.loginField, t).toLowerCase() }),
        },
    ];
};
