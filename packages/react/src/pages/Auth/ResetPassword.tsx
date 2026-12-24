import { translator, withoutRequiredMarks, type AuthResetPasswordProps, type SharedProps } from '@halogenhq/core';
import { Link } from '@inertiajs/react';
import { useMemo } from 'react';
import { FormRenderer } from '@/components/form/form-renderer';
import { RenderHook } from '@/components/render-hook';
import { SubmitButton } from '@/components/submit-button';
import { Button } from '@/components/patterns/button';
import { FieldGroup } from '@/components/ui/field';
import { useFormSelector, useFormStore } from '@/hooks/use-form-store';
import AuthLayout from '@/layouts/auth-layout';
import { useTranslator } from '@/lib/i18n';
import type { PageLayout } from '@/types';

type Props = AuthResetPasswordProps;

// The emailed link gives the address, which shows read-only. A link that expired offers a new one instead.
export default function ResetPassword(props: Props) {
    return props.isExpired ? <Expired url={props.requestPasswordResetUrl} /> : <NewPassword {...props} />;
}

function Expired({ url }: { url: string }) {
    const t = useTranslator();
    return (
        <Button className="w-full" render={<Link href={url} />}>
            {t('auth.password_reset.expired.action')}
        </Button>
    );
}

function NewPassword({ form, url, token, email }: Props) {
    const t = useTranslator();
    const components = useMemo(() => withoutRequiredMarks(form.components), [form.components]);
    const store = useFormStore({
        components,
        operation: 'create',
        record: { email },
    });
    const processing = useFormSelector(store, (form) => form.processing);

    return (
        <>
            <RenderHook hook="resetPasswordFormBefore" />
            <form
                noValidate
                onSubmit={(event) => {
                    event.preventDefault();
                    store.submit('post', url, undefined, (values) => ({ ...values, token, email }));
                }}
            >
                <FieldGroup>
                    <FormRenderer store={store} resourceUrl={url} columns={form.columns} />
                    <SubmitButton pending={processing} className="w-full">
                        {t('auth.password_reset.reset.action')}
                    </SubmitButton>
                </FieldGroup>
            </form>
            <RenderHook hook="resetPasswordFormAfter" />
        </>
    );
}

ResetPassword.layout = (props: Props & SharedProps): PageLayout => {
    const t = translator(props);
    return [
        AuthLayout,
        props.isExpired
            ? {
                  title: t('auth.password_reset.expired.title'),
                  description: t('auth.password_reset.expired.description'),
              }
            : { title: t('auth.password_reset.reset.title'), description: t('auth.password_reset.reset.description') },
    ];
};
