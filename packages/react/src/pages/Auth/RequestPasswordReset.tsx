import { loginLabel, translator, type AuthRequestPasswordResetProps, type SharedProps } from '@halogenhq/core';
import { FormRenderer } from '@/components/form/form-renderer';
import { RenderHook } from '@/components/render-hook';
import { AuthLink } from '@/components/auth-link';
import { SubmitButton } from '@/components/submit-button';
import { FieldGroup } from '@/components/ui/field';
import { useFormSelector, useFormStore } from '@/hooks/use-form-store';
import AuthLayout from '@/layouts/auth-layout';
import { useTranslator } from '@/lib/i18n';
import type { PageLayout } from '@/types';

type Props = AuthRequestPasswordResetProps;

// The answer is the same toast whether or not an account matches, so that the page doesn't tell who has one.
export default function RequestPasswordReset({ form, url, loginUrl }: Props) {
    const t = useTranslator();
    const store = useFormStore({ components: form.components, operation: 'create' });
    const processing = useFormSelector(store, (form) => form.processing);

    return (
        <>
            <RenderHook hook="requestPasswordResetFormBefore" />
            <form
                noValidate
                onSubmit={(event) => {
                    event.preventDefault();
                    store.submit('post', url);
                }}
            >
                <FieldGroup>
                    <FormRenderer store={store} resourceUrl={url} columns={form.columns} />
                    <SubmitButton pending={processing} className="w-full">
                        {t('auth.password_reset.request.action')}
                    </SubmitButton>
                    <AuthLink href={loginUrl}>{t('auth.password_reset.request.back')}</AuthLink>
                </FieldGroup>
            </form>
            <RenderHook hook="requestPasswordResetFormAfter" />
        </>
    );
}

RequestPasswordReset.layout = (props: SharedProps): PageLayout => {
    const t = translator(props);
    return [
        AuthLayout,
        {
            title: t('auth.password_reset.request.title'),
            description: t('auth.password_reset.request.description', {
                login: loginLabel(props.panel.loginField, t).toLowerCase(),
            }),
        },
    ];
};
