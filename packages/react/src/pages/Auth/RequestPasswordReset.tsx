import { loginLabel, translator, type AuthRequestPasswordResetProps, type SharedProps } from '@halogenhq/core';
import { Link } from '@inertiajs/react';
import { FormRenderer } from '@/components/form-renderer';
import { Button } from '@/components/ui/button';
import { FieldGroup } from '@/components/ui/field';
import { useFormStore } from '@/lib/form-store';
import { useTranslator } from '@/lib/i18n';
import type { LayoutProps } from '@/types';

type Props = AuthRequestPasswordResetProps;

/**
 * Asks for a link to reset a forgotten password, through the form that the page builds. The answer is the same toast
 * whether or not an account matches, so that the page doesn't tell who has one. "Back to login" is a link, styled as
 * one.
 */
export default function RequestPasswordReset({ form, url, loginUrl }: Props) {
    const t = useTranslator();
    const store = useFormStore(form.components, 'create');

    return (
        <form
            onSubmit={(event) => {
                event.preventDefault();
                store.submit('post', url);
            }}
        >
            <FieldGroup>
                <FormRenderer store={store} resourceUrl={url} columns={form.columns} />
                <Button type="submit" disabled={store.processing} className="w-full">
                    {t('auth.password_reset.request.action')}
                </Button>
                <Link
                    href={loginUrl}
                    className="self-center text-sm text-primary-text underline underline-offset-4 hover:no-underline"
                >
                    {t('auth.password_reset.request.back')}
                </Link>
            </FieldGroup>
        </form>
    );
}

RequestPasswordReset.layout = (props: SharedProps): LayoutProps => {
    const t = translator(props);
    return {
        title: t('auth.password_reset.request.title'),
        description: t('auth.password_reset.request.description', {
            login: loginLabel(props.panel.loginField, t).toLowerCase(),
        }),
    };
};
