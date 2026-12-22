import type { IconEntry } from '@halogenhq/core';
import { IconValue } from '@/components/columns/icon-column';
import { cn } from '@/lib/cn';

export function IconEntryContent({ component, value }: { component: IconEntry; value: unknown }) {
    const format = { ...component, size: component.size ?? 'lg', labelBooleans: true };
    if (Array.isArray(value) && !component.boolean && value.length) {
        return (
            <div className={cn('flex items-center gap-2 text-sm text-foreground', component.wrap && 'flex-wrap')}>
                {value.map((item, index) => (
                    <IconValue key={index} format={format} value={item} placeholder={component.placeholder} />
                ))}
            </div>
        );
    }
    return (
        <div className="flex text-sm text-foreground">
            <IconValue format={format} value={value} placeholder={component.placeholder} />
        </div>
    );
}
