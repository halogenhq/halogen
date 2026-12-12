import type { ReactNode } from 'react';
import { cn } from '@/lib/cn';

/** A label and its value in a description list. */
export interface DescriptionItem {
    key: string;
    label: ReactNode;
    value: ReactNode;
}

/** Label and value pairs, each stacked, and side by side once the list has the room. */
export function DescriptionList({ items, className }: { items: DescriptionItem[]; className?: string }) {
    return (
        <div className={cn('description-list', className)}>
            <dl>
                {items.map((item) => (
                    <div key={item.key}>
                        <dt>{item.label}</dt>
                        <dd>{item.value}</dd>
                    </div>
                ))}
            </dl>
        </div>
    );
}
