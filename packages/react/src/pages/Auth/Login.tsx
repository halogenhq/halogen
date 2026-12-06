import { loginLabel, translator, type SharedProps, type AuthLoginProps } from '@halogenhq/core';
import { Link, router } from '@inertiajs/react';
import { FormRenderer } from '@/components/form-renderer';
import { RenderHook } from '@/components/render-hook';
import { SubmitButton } from '@/components/submit-button';
import { FieldGroup } from '@/components/ui/field';
import { useFormStore } from '@/lib/form-store';
import { useTranslator } from '@/lib/i18n';
import type { LayoutProps } from '@/types';

type Props = AuthLoginProps;

/**
 * The login form that the panel's login page builds: the login, the password, which the user may reveal unless the
 * panel says otherwise, and "Remember me", around whatever else the page sets, such as a notice. A failed login keeps
 * the form, with the error on the login field, which takes the focus; over the limit, the error names the seconds to
 * wait. The "Forgot password?" link leads to the password reset when the panel has one.
 */
export default function Login({ form, url, requestPasswordResetUrl }: Props) {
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
