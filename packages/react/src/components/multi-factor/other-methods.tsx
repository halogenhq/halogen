import { Link } from '@inertiajs/react';
import { FingerprintIcon, MailIcon, SmartphoneIcon, type LucideIcon } from 'lucide-react';
import { ON_CARD, WRAPS } from '@/components/auth-link';
import { Button } from '@/components/patterns/button';
import { FieldSeparator } from '@/components/ui/field';
import { useTranslator } from '@/lib/i18n';

// Of each built-in provider. A host's provider shows its label alone.
const ICONS = new Map<string, LucideIcon>([
    ['app', SmartphoneIcon],
    ['email', MailIcon],
    ['passkey', FingerprintIcon],
]);

type Props = {
    url: string;
    providers: { id: string; label: string }[];
    onLeave: () => void;
    // Shows the factor where the challenge is, in place of a visit to `url`.
    onChoose?: (provider: string) => void;
};

export function OtherMethods({ url, providers, onLeave, onChoose }: Props) {
    const t = useTranslator();
    if (providers.length === 0) return null;
    return (
        <nav aria-label={t('auth.multi_factor.challenge.methods')} className="flex flex-col gap-4">
            <FieldSeparator className={ON_CARD}>{t('auth.multi_factor.challenge.methods')}</FieldSeparator>
            <div className="flex flex-col gap-2">
                {providers.map(({ id, label }) => {
                    const ProviderIcon = ICONS.get(id);
                    return (
                        <Button
                            key={id}
                            variant="outline"
                            className={WRAPS}
                            {...(!onChoose && {
                                render: <Link href={`${url}?${new URLSearchParams({ provider: id })}`} replace />,
                            })}
                            onClick={() => {
                                onLeave();
                                onChoose?.(id);
                            }}
                        >
                            {ProviderIcon && <ProviderIcon aria-hidden="true" />}
                            {label}
                        </Button>
                    );
                })}
            </div>
        </nav>
    );
}
