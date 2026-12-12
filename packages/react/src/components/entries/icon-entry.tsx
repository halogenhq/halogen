import type { IconEntry } from '@halogenhq/core';
import { IconValue } from '@/components/columns/icon-column';
import { cn } from '@/lib/cn';

/**
 * The value as an icon column shows it (see `IconColumnCell`), large by default: with `boolean`, a check or a cross in
 * success or danger beside its label, yes or no unless `labels` names it, and otherwise the icon that `icons[value]`
 * names, with its value's label from `labels` beside it; with `iconOnly`, the label shows on hover and focus of it. A
 * list shows an icon for each item, on one line or, with `wrap`, on as many as they take. Without a value it shows its
 * `placeholder`.
 */
export function IconEntryContent({ component, value }: { component: IconEntry; value: unknown }) {
    const format = { ...component, size: component.size ?? 'lg', labelBooleans: true };
    if (Array.isArray(value) && !component.boolean && value.length) {
        return (
            <div className={cn('flex items-center gap-2 text-sm text-foreground', component.wrap && 'flex-wrap')}>
                {value.map((item, index) => (
                    <IconValue key={index} format={format} value={item} />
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
