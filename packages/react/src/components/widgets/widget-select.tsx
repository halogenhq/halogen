import { afterWrites } from '@halogenhq/core';
import { router } from '@inertiajs/react';
import { SelectTrigger as QuietTrigger } from '@ui-sdk/react/select';
import { ChevronDownIcon } from 'lucide-react';
import { useState } from 'react';
import { Button } from '@/components/patterns/button';
import { Select, SelectContent, SelectGroup, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';

// The widget's name, under which the query string carries its own keys, as `revenue[filter]=year`, and its prop, which
// a pick reloads alone.
export type WidgetReload = { name: string; prop: string };

type Props = {
    label: string;
    reload: WidgetReload;
    queryKey: string;
    value: string;
    items: { value: string; label: string }[];
    // Without a box, beside a label that says what it is of.
    quiet?: boolean;
};

// A chart's filter or a stat's range. The reload waits for a save in flight, whose page would replace what loads before
// it, and the select shows the pick while it loads.
export function WidgetSelect({ label, reload, queryKey, value, items, quiet = false }: Props) {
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
            {quiet ? (
                <QuietTrigger aria-label={label} render={<Button variant="ghost" size="sm" />}>
                    <SelectValue />
                    <ChevronDownIcon aria-hidden="true" />
                </QuietTrigger>
            ) : (
                <SelectTrigger aria-label={label} size="sm">
                    <SelectValue />
                </SelectTrigger>
            )}
            <SelectContent>
                <SelectGroup>
                    {items.map((item) => (
                        <SelectItem key={item.value} value={item.value}>
                            {item.label}
                        </SelectItem>
                    ))}
                </SelectGroup>
            </SelectContent>
        </Select>
    );
}
