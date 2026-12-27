import type { RecordView as View } from '@halogenhq/core';
import { RecordView } from '@/components/record-view';
import { Skeleton } from '@/components/ui/skeleton';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

type Props = {
    // Without it, the record is still loading.
    view?: View;
    heading: string;
    className: string;
};

export function RecordViewBody({ view, heading, className }: Props) {
    const t = useTranslator();
    return (
        <div className={className} aria-busy={!view || undefined}>
            {view ? (
                <RecordView {...view} fillsPage={false} />
            ) : (
                <>
                    <span className="sr-only">{t('actions.modal.loading', { label: heading })}</span>
                    <EntriesSkeleton />
                </>
            )}
        </div>
    );
}

// The page of the list doesn't hold the record's entries, so a few stand for them.
function EntriesSkeleton() {
    return (
        <div aria-hidden="true" className="flex flex-col gap-6">
            {['w-1/2', 'w-3/4', 'w-1/3', 'w-2/3'].map((width) => (
                <div key={width} className="flex flex-col gap-1">
                    <Skeleton className="h-4 w-20" />
                    <Skeleton className={cn('h-5', width)} />
                </div>
            ))}
        </div>
    );
}
