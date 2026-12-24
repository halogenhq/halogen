import { translator, withoutRequiredMarks, type AuthRegisterProps, type SharedProps } from '@halogenhq/core';
import { Link, router } from '@inertiajs/react';
import { useMemo } from 'react';
import { FormRenderer } from '@/components/form/form-renderer';
import { AUTH_LINK } from '@/components/auth-link';
import { SubmitButton } from '@/components/submit-button';
import { FieldDescription, FieldGroup } from '@/components/ui/field';
import { useFormSelector, useFormStore } from '@/hooks/use-form-store';
import AuthLayout from '@/layouts/auth-layout';
import { useTranslator } from '@/lib/i18n';
import type { PageLayout } from '@/types';

type Props = AuthRegisterProps;

// A sign-up that goes through leads to the email verification prompt or to the panel.
export default function Register({ form, url, loginUrl }: Props) {
    const t = useTranslator();
    const components = useMemo(() => withoutRequiredMarks(form.components), [form.components]);
    const store = useFormStore({ components, operation: 'create' });
    const processing = useFormSelector(store, (form) => form.processing);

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
                    <SubmitButton pending={processing} className="w-full">
                        {t('auth.registration.action')}
                    </SubmitButton>
                </FieldGroup>
            </form>
            <FieldDescription className="text-center nth-last-2:mt-0">
                {t('auth.registration.have_account')}{' '}
                <Link href={loginUrl} className={AUTH_LINK}>
                    {t('auth.registration.log_in')}
                </Link>
            </FieldDescription>
        </>
    );
}

Register.layout = (props: SharedProps): PageLayout => {
    const t = translator(props);
    return [AuthLayout, { title: t('auth.registration.title'), description: t('auth.registration.description') }];
};
