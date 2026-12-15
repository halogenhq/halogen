import { translator, type SharedProps, type AuthEmailVerificationPromptProps } from '@halogenhq/core';
import { Form, router, usePage } from '@inertiajs/react';
import { AuthLinkButton } from '@/components/auth-link';
import { SubmitButton } from '@/components/submit-button';
import AuthLayout from '@/layouts/auth-layout';
import { useTranslator } from '@/lib/i18n';
import type { PageLayout } from '@/types';

type Props = AuthEmailVerificationPromptProps;

// A user whose email isn't verified sees this instead of the panel.
export default function EmailVerificationPrompt() {
    const { panel } = usePage().props;
    const t = useTranslator();

    return (
        <div className="flex flex-col gap-3">
            <Form action={`${panel.path}/verify-email`} method="post">
                {({ processing }) => (
                    <SubmitButton pending={processing} className="w-full">
                        {t('auth.email_verification.resend')}
                    </SubmitButton>
                )}
            </Form>
            <AuthLinkButton
                onClick={() => router.post(`${panel.path}/logout`, {}, { onSuccess: () => router.flushAll() })}
            >
                {t('layout.user_menu.logout')}
            </AuthLinkButton>
        </div>
    );
}

EmailVerificationPrompt.layout = (props: Props & SharedProps): PageLayout => {
    const t = translator(props);
    return [
        AuthLayout,
        {
            title: t('auth.email_verification.title'),
            description: t('auth.email_verification.description', { email: props.email }),
        },
    ];
};
