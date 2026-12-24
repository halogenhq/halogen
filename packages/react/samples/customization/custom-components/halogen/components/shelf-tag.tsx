import type { CustomLayoutProps } from '@halogenhq/core';
import type { ReactNode } from 'react';

export default function ShelfTag({ component, slots }: CustomLayoutProps<{ currency: string }, ReactNode>) {
    return (
        <div className="grid gap-4 border border-dashed p-4">
            <span>{component.props.currency}</span>
            {slots}
        </div>
    );
}
