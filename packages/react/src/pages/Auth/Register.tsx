import { translator, type AuthRegisterProps, type SharedProps } from '@halogenhq/core';
import { Link, router } from '@inertiajs/react';
import { FormRenderer } from '@/components/form-renderer';
import { SubmitButton } from '@/components/submit-button';
import { FieldGroup } from '@/components/ui/field';
import { useFormStore } from '@/lib/form-store';
import { useTranslator } from '@/lib/i18n';
import type { LayoutProps } from '@/types';

type Props = AuthRegisterProps;

/**
 * The sign-up form that the panel's registration page builds: the name, the login, and the password twice, which the
 * user may reveal unless the panel says otherwise, around whatever else the page sets. A refused sign-up keeps the
 * form with its errors; a sign-up that goes through leads to the email verification prompt or to the panel. "Log in"
 * leads back to the login page for those who have an account.
 */
export default function Register({ form, url, loginUrl }: Props) {
    const t = useTranslator();
    const store = useFormStore(form.components, 'create');

    return (
        <>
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
                        {t('auth.registration.action')}
                    </SubmitButton>
                </FieldGroup>
            </form>
            {loginUrl && (
                <p className="text-center text-sm text-muted-foreground">
                    {t('auth.registration.have_account')}{' '}
                    <Link href={loginUrl} className="text-primary-text underline underline-offset-4 hover:no-underline">
                        {t('auth.registration.log_in')}
                    </Link>
                </p>
            )}
        </>
    );
}

Register.layout = (props: SharedProps): LayoutProps => {
    const t = translator(props);
    return { title: t('auth.registration.title'), description: t('auth.registration.description') };
};
