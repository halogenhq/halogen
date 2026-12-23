import type { ComponentProps } from 'react';
import { ToggleGroup } from '@/components/ui/toggle-group';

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

export { ToggleGroupItem as Segment } from '@/components/ui/toggle-group';
