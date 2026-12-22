import { colorClass } from '@halogenhq/core';
import { CircleAlertIcon } from 'lucide-react';
import { controlSurface } from '@/components/fields/control-state';
import { EmptyState } from '@/components/patterns/empty-state';
import { Button } from '@/components/ui/button';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

// In the place of a page's content that threw as it drew. The panel around it goes on.
export function PageFailed({ retry }: { retry: () => void }) {
    const t = useTranslator();
    return (
        <div role="alert">
            <EmptyState
                icon={<CircleAlertIcon />}
                title={t('errors.page_failed')}
                description={t('errors.descriptions.page_failed')}
                actions={
                    <>
                        <Button
                            variant="outline"
                            className={cn('h-control', controlSurface)}
                            onClick={() => window.location.reload()}
                        >
                            {t('errors.actions.reload')}
                        </Button>
                        <Button className={cn('h-control', colorClass('primary', 'solid'))} onClick={retry}>
                            {t('errors.actions.retry')}
                        </Button>
                    </>
                }
            />
        </div>
    );
}
