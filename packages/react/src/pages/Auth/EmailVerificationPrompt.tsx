import { translator, type SharedProps, type AuthEmailVerificationPromptProps } from '@halogenhq/core';
import { Form, router, usePage } from '@inertiajs/react';
import { SubmitButton } from '@/components/submit-button';
import { Button } from '@/components/ui/button';
import { useTranslator } from '@/lib/i18n';
import type { LayoutProps } from '@/types';

type Props = AuthEmailVerificationPromptProps;

/** What a user whose email isn't verified sees instead of the panel: a new link, or a way out. */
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
            <Button
                variant="link"
                onClick={() => router.post(`${panel.path}/logout`, {}, { onSuccess: () => router.flushAll() })}
            >
                {t('layout.user_menu.logout')}
            </Button>
        </div>
    );
}

EmailVerificationPrompt.layout = (props: Props & SharedProps): LayoutProps => {
    const t = translator(props);
    return {
        title: t('auth.email_verification.title'),
        description: t('auth.email_verification.description', { email: props.email }),
    };
};
