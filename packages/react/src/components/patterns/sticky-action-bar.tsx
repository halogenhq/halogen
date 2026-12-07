import { cn } from 'cn';
import type { ReactNode } from 'react';

/** A form's actions, held at the bottom of the window while the form scrolls, with the toasts rising above them. */
export function StickyActionBar({ className, children }: { className?: string; children: ReactNode }) {
    return (
        <div data-sticky-action-bar="" className={cn('sticky-action-bar', className)}>
            {children}
        </div>
    );
}
