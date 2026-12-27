import { sortable, sortableMessage, type SortableOptions } from '@halogenhq/core/sortable';
import { createParts, type PartProps } from '@ui-sdk/react/primitive';
import { GripVerticalIcon } from 'lucide-react';
import type { ReactNode } from 'react';
import { NameTip } from '@/components/patterns/tip';
import { Button } from '@/components/patterns/button';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

const parts = createParts(sortable, { root: 'div', item: 'div', handle: 'button' });

type ListProps = Omit<PartProps<'div', { order: string[] }>, 'children' | 'onChange'> & {
    // The keys of the items, in order.
    keys: string[];
    // Runs once a move of the item `moved` drops.
    onReorder: (keys: string[], moved: string) => void;
    orientation?: SortableOptions['orientation'];
    preview?: SortableOptions['preview'];
    step?: SortableOptions['step'];
    // `order` is the one that a move shows while an item is up.
    children: (order: string[]) => ReactNode;
};

// Core's `sortable` primitive, whose keys `SortableInstructions` describe to screen readers. `render` draws the list as
// another element, such as a table's body.
export function SortableList({ keys, onReorder, orientation, preview, step, children, ...props }: ListProps) {
    const t = useTranslator();
    return (
        <parts.Root
            {...props}
            value={keys}
            onValueChange={(next, { moved }) => onReorder(next, moved)}
            orientation={orientation}
            preview={preview}
            step={step}
            message={sortableMessage(t)}
        >
            {({ order }: { order: string[] }) => children(order)}
        </parts.Root>
    );
}

// Every handle of a list points to them by `id`, for screen readers alone.
export function SortableInstructions({ id }: { id: string }) {
    const t = useTranslator();
    return (
        <span id={id} hidden>
            {t('forms.fields.sortable.instructions')}
        </span>
    );
}

// `render` draws the item as another element, such as a table's row.
export function SortableItem({ value, className, ...props }: { value: string } & PartProps<'div'>) {
    return (
        <parts.Item
            {...props}
            value={value}
            className={cn(
                'data-dragging:relative data-dragging:z-10 data-dragging:translate-x-(--drag-x) data-dragging:translate-y-(--drag-y) data-dragging:shadow-lg data-moving:outline-2 data-moving:outline-offset-2 data-moving:outline-ring',
                typeof className === 'string' ? className : undefined,
            )}
        />
    );
}

// Named after the item's `label`.
export function SortableHandle({
    value,
    label,
    instructions,
    size = 'sm',
    className,
}: {
    value: string;
    label: string;
    // The id of the list's `SortableInstructions`.
    instructions: string;
    // `xs` fits inside a chip.
    size?: 'xs' | 'sm';
    className?: string;
}) {
    const t = useTranslator();
    return (
        <NameTip
            name={t('forms.fields.sortable.handle', { label })}
            render={
                <parts.Handle
                    value={value}
                    label={label}
                    aria-describedby={instructions}
                    className={cn('cursor-grab touch-none active:cursor-grabbing', className)}
                    render={<Button variant="ghost" size={`icon-${size}`} />}
                />
            }
        >
            <GripVerticalIcon aria-hidden="true" />
        </NameTip>
    );
}
