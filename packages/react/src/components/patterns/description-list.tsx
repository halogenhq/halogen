import type { ReactNode } from 'react';
import { cn } from '@/lib/cn';

export interface DescriptionItem {
    key: string;
    label: ReactNode;
    value: ReactNode;
}

// Label and value pairs, each stacked, and side by side once the list has the room.
export function DescriptionList({ items, className }: { items: DescriptionItem[]; className?: string }) {
    return (
        <div className={cn('@container min-w-0', className)}>
            <dl className="grid gap-4 text-sm">
                {items.map((item) => (
                    <div
                        key={item.key}
                        className="grid min-w-0 gap-1 @md:grid-cols-[minmax(--spacing(32),1fr)_minmax(0,2fr)] @md:gap-4"
                    >
                        <dt className="text-muted-foreground">{item.label}</dt>
                        <dd className="min-w-0 wrap-anywhere">{item.value}</dd>
                    </div>
                ))}
            </dl>
        </div>
    );
}
