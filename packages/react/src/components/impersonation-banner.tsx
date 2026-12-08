import { router, usePage } from '@inertiajs/react';
import { useState } from 'react';
import { Banner } from '@/components/patterns/banner';
import { Button } from '@/components/ui/button';
import { useTranslator } from '@/lib/i18n';

/**
 * What every page says while another user acts as the logged-in one, as the shared `auth.impersonation` tells: "You're
 * acting as Ann", with "Stop impersonating", which logs the impersonator back in.
 */
export function ImpersonationBanner() {
    const { auth } = usePage().props;
    const t = useTranslator();
    const [stopping, setStopping] = useState(false);
    const impersonation = auth.impersonation;
    if (!impersonation || !auth.user) return null;

    return (
        <Banner
            tone="warning"
            className="rounded-none border-x-0 border-t-0 px-page"
            actions={
                <Button
                    type="button"
                    variant="outline"
                    size="sm"
                    disabled={stopping}
                    onClick={() =>
                        router.delete(impersonation.stopUrl, {
                            onStart: () => setStopping(true),
                            onFinish: () => setStopping(false),
                            onSuccess: () => router.flushAll(),
                        })
                    }
                >
                    {t('auth.impersonation.stop')}
                </Button>
            }
        >
            {t('auth.impersonation.banner', { name: auth.user.name })}
        </Banner>
    );
}
