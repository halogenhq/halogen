import type { ReactNode } from 'react';
import { Card } from '@/components/ui/card';
import { Skeleton } from '@/components/ui/skeleton';
import { useTranslator } from '@/lib/i18n';

// They stand in for a table while it loads.
const SKELETON_ROWS = 3;

// A relation's table while its records, or the managers' own code, are on their way.
export function TableSkeleton({ label, heading }: { label: string; heading?: ReactNode }) {
    const t = useTranslator();
    return (
        <Card className="gap-0 divide-y py-0" aria-busy>
            <span className="sr-only">{t('table.loading', { label })}</span>
            {heading && <div className="px-4 py-3">{heading}</div>}
            {Array.from({ length: SKELETON_ROWS }, (_, row) => (
                <div key={row} aria-hidden className="flex h-10 items-center px-4">
                    <Skeleton className="h-4 w-full" />
                </div>
            ))}
        </Card>
    );
}
