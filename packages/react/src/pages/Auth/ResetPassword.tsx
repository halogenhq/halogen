import { colorClass, translator, type AuthResetPasswordProps, type SharedProps } from '@halogenhq/core';
import { Link, usePage } from '@inertiajs/react';
import { FormRenderer } from '@/components/form/form-renderer';
import { RenderHook } from '@/components/render-hook';
import { SubmitButton } from '@/components/submit-button';
import { Button } from '@/components/ui/button';
import { FieldGroup } from '@/components/ui/field';
import { useFormSelector, useFormStore } from '@/hooks/use-form-store';
import AuthLayout from '@/layouts/auth-layout';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import type { PageLayout } from '@/types';

type Props = AuthResetPasswordProps;

// The emailed link gives the login, which shows read-only. A link that expired offers a new one instead.
export default function ResetPassword(props: Props) {
    return props.isExpired ? <Expired url={props.requestPasswordResetUrl} /> : <NewPassword {...props} />;
}

function Expired({ url }: { url: string }) {
    const t = useTranslator();
    return (
        <Button className={cn('h-control w-full', colorClass('primary', 'solid'))} render={<Link href={url} />}>
            {t('auth.password_reset.expired.action')}
        </Button>
    );
}

function NewPassword({ form, url, token, login }: Props) {
    const { panel } = usePage().props;
    const t = useTranslator();
    const store = useFormStore({
        components: form.components,
        operation: 'create',
        record: { [panel.loginField]: login },
    });
    const processing = useFormSelector(store, (form) => form.processing);

    return (
        <>
            <RenderHook hook="resetPasswordFormBefore" />
            <form
                noValidate
                onSubmit={(event) => {
                    event.preventDefault();
                    store.submit('post', url, undefined, (values) => ({ ...values, token, [panel.loginField]: login }));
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
