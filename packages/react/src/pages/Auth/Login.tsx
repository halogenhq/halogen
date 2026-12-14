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
import { cn } from '@/lib/cn';
import { useFormStore } from '@/lib/form-store';
import { useTranslator } from '@/lib/i18n';
import type { LayoutProps } from '@/types';

type Props = AuthLoginProps;

/** The plain login form that the page draws before the bundle runs, which posts without it. */
const FRAME = 'form[data-halogen-login]';

/** What the user typed into the plain login form, and the field they are in, if the page still shows it. */
function readFrame(loginField: string) {
    const frame = document.querySelector<HTMLFormElement>(FRAME);
    if (!frame) return undefined;
    const active = document.activeElement;
    const focused = active instanceof HTMLInputElement && frame.contains(active) ? active.name : undefined;
    return { draft: frameDraft(new FormData(frame), loginField), focused };
}

/**
 * The login form that the panel's login page builds: the login, the password, which the user may reveal unless the
 * panel says otherwise, and "Remember me", around whatever else the page sets, such as a notice. A failed login keeps
 * the form, with the error on the login field, which takes the focus; over the limit, the error names the seconds to
 * wait. The "Forgot password?" link leads to the password reset when the panel has one, and "Sign up" to its
 * registration. Under the form, a button for each provider of the panel's social login leads away to the provider, as a
 * plain link since the redirect leaves the application.
 *
 * Before the bundle runs, the page shows a plain form that logs in without it. This form takes its place: it starts
 * from what the user typed there, takes the focus of the field they were in and removes it.
 */
export default function Login({ form, url, requestPasswordResetUrl, registrationUrl, socialProviders = [] }: Props) {
    const t = useTranslator();
    const { panel } = usePage().props;
    const [frame] = useState(() => readFrame(panel.loginField));
    const store = useFormStore(form.components, 'create', undefined, undefined, undefined, undefined, frame?.draft);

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

Login.layout = (props: SharedProps): LayoutProps => {
    const t = translator(props);
    return {
        title: t('auth.login.title'),
        description: t('auth.login.description', { login: loginLabel(props.panel.loginField, t).toLowerCase() }),
    };
};
