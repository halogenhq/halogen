import { watchStuck } from '@halogenhq/core';
import type { ReactNode } from 'react';
import { cn } from '@/lib/cn';

export function StickyActionBar({ className, children }: { className?: string; children: ReactNode }) {
    return (
        <div ref={markStuck} data-sticky-action-bar="" className={cn('sticky-action-bar', className)}>
            {children}
        </div>
    );
}

const markStuck = (bar: HTMLDivElement) => watchStuck(bar);
