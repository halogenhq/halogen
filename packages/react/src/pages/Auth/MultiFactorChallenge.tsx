import { translator, type AuthMultiFactorChallengeProps, type SharedProps } from '@halogenhq/core';
import { challengeDescription } from '@halogenhq/core/password-confirmation';
import { router, usePage } from '@inertiajs/react';
import { AuthLink, AuthLinkButton } from '@/components/auth-link';
import { Challenge, resendCode, useChallengeVisit } from '@/components/multi-factor/challenge';
import { useRecoveryCode } from '@/components/multi-factor/code-fields';
import AuthLayout from '@/layouts/auth-layout';
import { useTranslator } from '@/lib/i18n';
import type { PageLayout } from '@/types';

type Props = AuthMultiFactorChallengeProps;

// The second step of a login, or of a session that logged in elsewhere. The way out leads back to the login, or logs
// the session out.
export default function MultiFactorChallenge(challenge: Props) {
    const { url, resendUrl, isLoggedIn, loginUrl } = challenge;
    const { panel } = usePage().props;
    const t = useTranslator();
    const [recovery, setRecovery] = useRecoveryCode();
    const form = useChallengeVisit(url);

    return (
        <>
            <Challenge
                challenge={challenge}
                form={form}
                submit={t('auth.multi_factor.challenge.verify')}
                recovery={recovery}
                onRecovery={setRecovery}
                onResend={(provider) => resendCode(resendUrl, provider)}
            />
            {isLoggedIn ? (
                <AuthLinkButton
                    onClick={() => router.post(`${panel.path}/logout`, {}, { onSuccess: () => router.flushAll() })}
                >
                    {t('layout.user_menu.logout')}
                </AuthLinkButton>
            ) : (
                <AuthLink href={loginUrl}>{t('auth.multi_factor.challenge.back')}</AuthLink>
            )}
        </>
    );
}

MultiFactorChallenge.layout = (props: Props & SharedProps): PageLayout => {
    const t = translator(props);
    const description = challengeDescription(props.provider);
    return [AuthLayout, { title: t('auth.multi_factor.challenge.title'), description: description && t(description) }];
};
