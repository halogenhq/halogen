import { afterVisits } from '@halogenhq/core';
import { router } from '@inertiajs/react';
import { memo, useState } from 'react';
import { controlSurface } from '@/components/fields/control-state';
import { Banner } from '@/components/patterns/banner';
import { Button } from '@/components/ui/button';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { useAuth } from '@/lib/panel-context';

// Every page shows it while another user acts as the logged-in one, as the shared `auth.impersonation` tells.
export const ImpersonationBanner = memo(function ImpersonationBanner() {
    const auth = useAuth();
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
                    className={cn('h-control-sm', controlSurface)}
                    disabled={stopping}
                    onClick={() => {
                        // The stop logs the impersonator back in, which a write or a visit still in flight would
                        // undo in a session that the cookie holds, as its answer carries the impersonated user's.
                        setStopping(true);
                        void afterVisits().then(() =>
                            router.delete(impersonation.stopUrl, {
                                onFinish: () => setStopping(false),
                                onSuccess: () => router.flushAll(),
                            }),
                        );
                    }}
                >
                    {t('auth.impersonation.stop')}
                </Button>
            }
        >
            {t('auth.impersonation.banner', { name: auth.user.name })}
        </Banner>
    );
});
