import { translator, type AuthRegisterProps, type SharedProps } from '@halogenhq/core';
import { Link, router } from '@inertiajs/react';
import { FormRenderer } from '@/components/form/form-renderer';
import { AUTH_LINK } from '@/components/auth-link';
import { SubmitButton } from '@/components/submit-button';
import { FieldGroup } from '@/components/ui/field';
import { useFormStore } from '@/hooks/use-form-store';
import { useTranslator } from '@/lib/i18n';
import type { LayoutProps } from '@/types';

type Props = AuthRegisterProps;

// A sign-up that goes through leads to the email verification prompt or to the panel.
export default function Register({ form, url, loginUrl }: Props) {
    const t = useTranslator();
    const store = useFormStore({ components: form.components, operation: 'create' });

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
            <p className="text-center text-sm text-muted-foreground">
                {t('auth.registration.have_account')}{' '}
                <Link href={loginUrl} className={AUTH_LINK}>
                    {t('auth.registration.log_in')}
                </Link>
            </p>
        </>
    );
}

Register.layout = (props: SharedProps): LayoutProps => {
    const t = translator(props);
    return { title: t('auth.registration.title'), description: t('auth.registration.description') };
};
