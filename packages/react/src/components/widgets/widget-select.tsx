import { afterWrites } from '@halogenhq/core';
import { router } from '@inertiajs/react';
import { useState } from 'react';
import { fieldSurface } from '@/components/fields/control-state';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { cn } from '@/lib/cn';

// The widget's name, under which the query string carries its own keys, as `revenue[filter]=year`, and its prop, which
// a pick reloads alone.
export type WidgetReload = { name: string; prop: string };

type Props = {
    label: string;
    reload: WidgetReload;
    queryKey: string;
    value: string;
    items: { value: string; label: string }[];
    className?: string;
};

// A chart's filter or a stat's range. The reload waits for a save in flight, whose page would replace what loads before
// it, and the select shows the pick while it loads.
export function WidgetSelect({ label, reload, queryKey, value, items, className }: Props) {
    const [picked, setPicked] = useState<string | null>(null);
    const pick = async (next: string | null) => {
        if (!next || next === value) return;
        setPicked(next);
        await afterWrites();
        router.reload({
            only: [reload.prop],
            data: { [reload.name]: { [queryKey]: next } },
            onFinish: () => setPicked(null),
        });
    };
    return (
        <Select items={items} value={picked ?? value} onValueChange={pick}>
            <SelectTrigger aria-label={label} size="sm" className={cn('w-auto', fieldSurface, className)}>
                <SelectValue />
            </SelectTrigger>
            <SelectContent className="p-1">
                {items.map((item) => (
                    <SelectItem key={item.value} value={item.value}>
                        {item.label}
                    </SelectItem>
                ))}
            </SelectContent>
        </Select>
    );
}
