import type { CustomLayoutProps } from '@halogenhq/core';
import type { ReactNode } from 'react';

export default function ShelfTag({ props, slots }: CustomLayoutProps<{ currency: string }, ReactNode>) {
    return (
        <div className="grid gap-4 border border-dashed p-4">
            <span>{props.currency}</span>
            {slots}
        </div>
    );
}
