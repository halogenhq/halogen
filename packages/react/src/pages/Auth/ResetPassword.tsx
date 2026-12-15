import { colorClass, translator, type AuthResetPasswordProps, type SharedProps } from '@halogenhq/core';
import { Link, usePage } from '@inertiajs/react';
import { FormRenderer } from '@/components/form/form-renderer';
import { RenderHook } from '@/components/render-hook';
import { SubmitButton } from '@/components/submit-button';
import { Button } from '@/components/ui/button';
import { FieldGroup } from '@/components/ui/field';
import { useFormStore } from '@/hooks/use-form-store';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import type { LayoutProps } from '@/types';

type Props = AuthResetPasswordProps;

/**
 * Sets a new password through the link that the password reset emailed, with the form that the page builds: the
 * login from the link, read-only, and the new password twice, which the user may reveal unless the panel says
 * otherwise. A link that expired offers a new one instead.
 */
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
                    <SubmitButton pending={store.processing} className="w-full">
                        {t('auth.password_reset.reset.action')}
                    </SubmitButton>
                </FieldGroup>
            </form>
            <RenderHook hook="resetPasswordFormAfter" />
        </>
    );
}

ResetPassword.layout = (props: Props & SharedProps): LayoutProps => {
    const t = translator(props);
    return props.isExpired
        ? { title: t('auth.password_reset.expired.title'), description: t('auth.password_reset.expired.description') }
        : { title: t('auth.password_reset.reset.title'), description: t('auth.password_reset.reset.description') };
};
