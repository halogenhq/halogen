import { CircleAlertIcon } from 'lucide-react';
import { EmptyState } from '@/components/patterns/empty-state';
import { Button } from '@/components/patterns/button';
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
                        <Button variant="outline" onClick={() => window.location.reload()}>
                            {t('errors.actions.reload')}
                        </Button>
                        <Button onClick={retry}>{t('errors.actions.retry')}</Button>
                    </>
                }
            />
        </div>
    );
}
