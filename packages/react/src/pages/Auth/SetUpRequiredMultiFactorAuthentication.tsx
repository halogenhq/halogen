import {
    colorClass,
    translator,
    type AuthSetUpRequiredMultiFactorAuthenticationProps,
    type SharedProps,
} from '@halogenhq/core';
import { Link, router, usePage } from '@inertiajs/react';
import { AuthLinkButton } from '@/components/auth-link';
import { MultiFactorAuthentication } from '@/components/multi-factor-authentication';
import { Button } from '@/components/ui/button';
import AuthLayout from '@/layouts/auth-layout';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import type { PageLayout } from '@/types';

type Props = AuthSetUpRequiredMultiFactorAuthenticationProps;

// A user whom the panel requires a second factor of sees this until they turn one on.
export default function SetUpRequiredMultiFactorAuthentication({ multiFactorAuthentication, continueUrl }: Props) {
    const { panel } = usePage().props;
    const t = useTranslator();

    return (
        <div className="flex flex-col gap-3">
            <MultiFactorAuthentication state={multiFactorAuthentication} variant="flat" />
            {continueUrl ? (
                <Button
                    className={cn('h-control w-full', colorClass('primary', 'solid'))}
                    render={<Link href={continueUrl} />}
                >
                    {t('auth.multi_factor.set_up.continue')}
                </Button>
            ) : (
                <AuthLinkButton
                    onClick={() => router.post(`${panel.path}/logout`, {}, { onSuccess: () => router.flushAll() })}
                >
                    {t('layout.user_menu.logout')}
                </AuthLinkButton>
            )}
        </div>
    );
}

SetUpRequiredMultiFactorAuthentication.layout = (props: SharedProps): PageLayout => {
    const t = translator(props);
    return [
        AuthLayout,
        {
            title: t('auth.multi_factor.set_up.title'),
            description: t('auth.multi_factor.set_up.description'),
        },
    ];
};
