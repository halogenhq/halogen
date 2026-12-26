import { translator, type AuthConfirmPasswordProps, type SharedProps } from '@halogenhq/core';
import { confirmationDescription } from '@halogenhq/core/password-confirmation';
import { usePage } from '@inertiajs/react';
import { AuthLink } from '@/components/auth-link';
import { resendCode, useChallengeVisit } from '@/components/multi-factor/challenge';
import { useRecoveryCode } from '@/components/multi-factor/code-fields';
import { PasswordConfirmationForm } from '@/components/password-confirmation-form';
import AuthLayout from '@/layouts/auth-layout';
import { useTranslator } from '@/lib/i18n';
import type { PageLayout } from '@/types';

type Props = AuthConfirmPasswordProps;

// A logged-in user confirms it's them before a visit that requires it. The server then returns to the page that the
// visit came from, as "Cancel" does.
export default function ConfirmPassword(confirmation: Props) {
    const { url, resendUrl, cancelUrl } = confirmation;
    const { panel } = usePage().props;
    const t = useTranslator();
    const [recovery, setRecovery] = useRecoveryCode();
    const form = useChallengeVisit(url);

    return (
        <>
            <PasswordConfirmationForm
                confirmation={confirmation}
                panelPath={panel.path}
                form={form}
                recovery={recovery}
                onRecovery={setRecovery}
                onResend={(provider) => resendCode(resendUrl, provider)}
            />
            <AuthLink href={cancelUrl}>{t('actions.cancel')}</AuthLink>
        </>
    );
}

ConfirmPassword.layout = (props: Props & SharedProps): PageLayout => {
    const t = translator(props);
    const description = confirmationDescription(props);
    return [AuthLayout, { title: t('auth.password_confirmation.title'), description: description && t(description) }];
};
