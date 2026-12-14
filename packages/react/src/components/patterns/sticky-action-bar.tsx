import type { ReactNode } from 'react';
import { cn } from '@/lib/cn';

// The row is the bar's child, since a scroll-state query styles what the stuck element holds, not the element.
export function StickyActionBar({ className, children }: { className?: string; children: ReactNode }) {
    return (
        <div data-sticky-action-bar="" className="sticky-action-bar">
            <div className={cn('sticky-action-bar-row', className)}>{children}</div>
        </div>
    );
}
