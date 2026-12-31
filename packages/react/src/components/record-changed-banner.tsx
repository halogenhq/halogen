import type { RecordChange } from '@halogenhq/core/realtime';
import { Banner } from '@/components/patterns/banner';
import { Button } from '@/components/patterns/button';
import { useTranslator } from '@/lib/i18n';

// Shows where another save changed a field that the user changed too, such as one of their own that a page from the
// history came before, or once another user deleted the record. A save that conflicts with nothing is in the form
// already, and says nothing.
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
    if (!change?.deleted && conflicts === 0) return null;
    const name = change?.by?.name ?? t('realtime.someone');
    if (change?.deleted) return <Banner tone="danger">{t('realtime.deleted_by', { name })}</Banner>;
    return (
        <Banner
            tone="warning"
            actions={
                <Button type="button" variant="outline" size="sm" onClick={onReview}>
                    {t('realtime.review_changes')}
                </Button>
            }
        >
            {t('realtime.saved_by', { name })}
        </Banner>
    );
}
