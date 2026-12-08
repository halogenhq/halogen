import { loginLabel, translator, type SharedProps, type AuthLoginProps } from '@halogenhq/core';
import { Link, router } from '@inertiajs/react';
import { FormRenderer } from '@/components/form-renderer';
import { Icon } from '@/components/icon';
import { RenderHook } from '@/components/render-hook';
import { SubmitButton } from '@/components/submit-button';
import { Button } from '@/components/ui/button';
import { FieldGroup, FieldSeparator } from '@/components/ui/field';
import { useFormStore } from '@/lib/form-store';
import { useTranslator } from '@/lib/i18n';
import type { LayoutProps } from '@/types';

type Props = AuthLoginProps;

/**
 * The login form that the panel's login page builds: the login, the password, which the user may reveal unless the
 * panel says otherwise, and "Remember me", around whatever else the page sets, such as a notice. A failed login keeps
 * the form, with the error on the login field, which takes the focus; over the limit, the error names the seconds to
 * wait. The "Forgot password?" link leads to the password reset when the panel has one, and "Sign up" to its
 * registration. Under the form, a button for each provider of the panel's social login leads away to the provider, as a
 * plain link since the redirect leaves the application.
 */
export default function Login({ form, url, requestPasswordResetUrl, registrationUrl, socialProviders = [] }: Props) {
    const t = useTranslator();
    const store = useFormStore(form.components, 'create');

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
                    <FormRenderer store={store} resourceUrl={url} columns={form.columns} />
                    <SubmitButton pending={store.processing} className="w-full">
                        {t('auth.login.actions.login')}
                    </SubmitButton>
                    {requestPasswordResetUrl && (
                        <Link
                            href={requestPasswordResetUrl}
                            className="self-center text-sm text-primary-text underline underline-offset-4 hover:no-underline"
                        >
                            {t('auth.login.forgot_password')}
                        </Link>
                    )}
                </FieldGroup>
            </form>
            {socialProviders.length > 0 && (
                <div className="flex flex-col gap-2">
                    <FieldSeparator>{t('auth.login.or')}</FieldSeparator>
                    {socialProviders.map((provider) => (
                        <Button key={provider.name} variant="outline" render={<a href={provider.url} />}>
                            {provider.icon && <Icon name={provider.icon} />}
                            {t('auth.login.continue_with', { provider: provider.label })}
                        </Button>
                    ))}
                </div>
            )}
            {registrationUrl && (
                <p className="text-center text-sm text-muted-foreground">
                    {t('auth.login.no_account')}{' '}
                    <Link
                        href={registrationUrl}
                        className="text-primary-text underline underline-offset-4 hover:no-underline"
                    >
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
