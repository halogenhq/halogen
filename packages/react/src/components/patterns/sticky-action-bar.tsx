import { watchStuck } from '@halogenhq/core';
import type { ReactNode } from 'react';
import { Card } from '@/components/ui/card';
import { cn } from '@/lib/cn';

// The buttons come main one first, which the end of the window's bar shows on a phone, where it takes the room that the
// others leave. The order of the focus, and the button that Enter in a field presses, stay the same.
export function StickyActionBar({ className, children }: { className?: string; children: ReactNode }) {
    return (
        <div ref={markStuck} data-sticky-action-bar="" className="group/bar sticky-action-bar">
            <Card
                size="sm"
                className={cn(
                    'flex-row flex-wrap items-center gap-2 overflow-visible px-(--card-spacing) group-data-stuck/bar:shadow-lg max-sm:flex-row-reverse max-sm:rounded-none max-sm:bg-transparent max-sm:p-0 max-sm:shadow-none! max-sm:ring-0 max-sm:*:data-[slot=button]:grow max-sm:*:data-[slot=button]:first:grow-999',
                    className,
                )}
            >
                {children}
            </Card>
        </div>
    );
}

const markStuck = (bar: HTMLDivElement) => watchStuck(bar);
