import { controlSurface } from '@/components/fields/control-state';
import { Banner } from '@/components/patterns/banner';
import { Button } from '@/components/ui/button';
import type { RecordChange } from '@/hooks/use-live-record';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

/**
 * What a live record form says of a save that another user made while it was open: "Bob saved this · Review changes"
 * where their save changed a field that the user changed too, whose button opens the choice of the values to keep, and
 * "Bob deleted this" once they deleted the record, which the form can then no longer save. A save that conflicts with
 * nothing is in the form already, and says nothing.
 */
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
