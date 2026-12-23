import type { ComponentProps } from 'react';
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';
import { cn } from '@/lib/cn';

type SegmentedProps = Omit<
    ComponentProps<typeof ToggleGroup>,
    'value' | 'onValueChange' | 'multiple' | 'variant' | 'spacing' | 'deselectable'
> & {
    value: string;
    onValueChange: (value: string) => void;
};

// One of a set, as joined buttons: what a list shows, not a value that a form holds, whose edge is a field's.
export function Segmented({ value, onValueChange, ...props }: SegmentedProps) {
    return (
        <ToggleGroup
            {...props}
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

export function Segment({ className, ...props }: ComponentProps<typeof ToggleGroupItem>) {
    return (
        <ToggleGroupItem
            {...props}
            className={cn(
                'h-control border-border aria-pressed:bg-accent data-pressed:selected-segment',
                // A segment's tooltip follows it in the group, so the last button isn't the last child.
                'group-data-horizontal/toggle-group:data-[spacing=0]:last-of-type:rounded-e-lg',
                className,
            )}
        />
    );
}
