import { Skeleton } from '@/components/ui/skeleton';
import { useTranslator } from '@/lib/i18n';

// They stand in for a table while it loads.
const SKELETON_ROWS = 3;

// A relation's table while its records, or the managers' own code, are on their way.
export function TableSkeleton({ label }: { label: string }) {
    const t = useTranslator();
    return (
        <div className="flex flex-col gap-3 rounded-lg border p-4" aria-busy>
            <span className="sr-only">{t('table.loading', { label })}</span>
            {Array.from({ length: SKELETON_ROWS }, (_, row) => (
                <Skeleton key={row} aria-hidden className="h-6 w-full" />
            ))}
        </div>
    );
}
