import { watchStuck } from '@halogenhq/core';
import type { ReactNode } from 'react';
import { cn } from '@/lib/cn';

// The buttons come main one first, which the end of the window's bar shows on a phone, where it takes the room that the
// others leave. The order of the focus, and the button that Enter in a field presses, stay the same.
export function StickyActionBar({ className, children }: { className?: string; children: ReactNode }) {
    return (
        <div ref={markStuck} data-sticky-action-bar="" className="sticky-action-bar">
            <div
                className={cn(
                    'flex flex-wrap items-center gap-2 max-sm:flex-row-reverse max-sm:*:data-[slot=button]:grow max-sm:*:data-[slot=button]:first:grow-999',
                    className,
                )}
            >
                {children}
            </div>
        </div>
    );
}

const markStuck = (bar: HTMLDivElement) => watchStuck(bar);
