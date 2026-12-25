import type { ComponentProps } from 'react';
import { ToggleGroup } from '@/components/ui/toggle-group';
import { cn } from '@/lib/cn';

// A segment's tooltip renders after it, which would keep the registry's group from rounding the last one.
const ROUND_END = '[&>button:last-of-type]:rounded-e-lg!';

type SegmentedProps = Omit<
    ComponentProps<typeof ToggleGroup>,
    'value' | 'onValueChange' | 'multiple' | 'variant' | 'spacing' | 'deselectable'
> & {
    value: string;
    onValueChange: (value: string) => void;
};

// One of a set, as joined buttons: what a list shows, not a value that a form holds, whose edge is a field's.
export function Segmented({ value, onValueChange, className, ...props }: SegmentedProps) {
    return (
        <ToggleGroup
            {...props}
            className={cn(ROUND_END, className)}
            variant="outline"
            spacing={0}
            deselectable={false}
            value={[value]}
            onValueChange={([next]) => {
                if (next !== undefined && next !== value) onValueChange(next);
            }}
        />
    );
}

export { ToggleGroupItem as Segment } from '@/components/ui/toggle-group';
