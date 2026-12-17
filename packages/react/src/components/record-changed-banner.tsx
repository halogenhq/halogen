import type { RecordChange } from '@halogenhq/core/realtime';
import { controlSurface } from '@/components/fields/control-state';
import { Banner } from '@/components/patterns/banner';
import { Button } from '@/components/ui/button';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

// Shows where another user's save changed a field that the user changed too, or once they deleted the record. A save
// that conflicts with nothing is in the form already, and says nothing.
export function RecordChangedBanner({
    change,
    conflicts,
    onReview,
}: {
    change: RecordChange | null;
    conflicts: number;
    onReview: () => void;
}) {
    const t = useTranslator();
    if (!change || (!change.deleted && conflicts === 0)) return null;
    const name = change.by?.name ?? t('realtime.someone');
    if (change.deleted) return <Banner tone="danger">{t('realtime.deleted_by', { name })}</Banner>;
    return (
        <Banner
            tone="warning"
            actions={
                <Button
                    type="button"
                    variant="outline"
                    size="sm"
                    className={cn('h-control-sm', controlSurface)}
                    onClick={onReview}
                >
                    {t('realtime.review_changes')}
                </Button>
            }
        >
            {t('realtime.saved_by', { name })}
        </Banner>
    );
}
