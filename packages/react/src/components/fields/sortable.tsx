import { sortable, sortableMessage, type SortableOptions } from '@halogenhq/core/sortable';
import { createParts, type PartProps } from '@ui-sdk/react/primitive';
import { GripVerticalIcon } from 'lucide-react';
import type { ReactNode } from 'react';
import { Button } from '@/components/ui/button';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

const parts = createParts(sortable, { root: 'div', item: 'div', handle: 'button' });

type ListProps = Omit<PartProps<'div', { order: string[] }>, 'children' | 'onChange'> & {
    /** The keys of the items, in order. */
    keys: string[];
    /** Takes the order that a move leaves, once it drops. */
    onReorder: (keys: string[]) => void;
    /** What screen readers call the item of `key`. */
    labelOf: (key: string) => string;
    orientation?: SortableOptions['orientation'];
    /** Draws the items in `order`, the order that a move shows while an item is up. */
    children: (order: string[]) => ReactNode;
};

/**
 * A list whose items the user reorders, on core's `sortable` primitive, whose parts `createParts` renders, and UI SDK's
 * `createReorder`: a pointer drags
 * an item by its handle, and on the handle, Space or Enter picks the item up, the arrow keys, Home and End move it, and
 * Space or Enter drops it, while Escape puts it back. Screen readers hear each step from the panel's catalog, and the
 * handles point to `SortableInstructions`, which describe the keys. `children` draws the items in the order that the
 * move shows, each a `SortableItem` with a `SortableHandle`, and the list's owner takes the new order once, on the
 * drop. `render` draws the list as another element, such as a table's body.
 */
export function SortableList({ keys, onReorder, labelOf, orientation, children, ...props }: ListProps) {
    const t = useTranslator();
    return (
        <parts.Root
            {...props}
            value={keys}
            onValueChange={onReorder}
            orientation={orientation}
            label={labelOf}
            message={sortableMessage(t)}
        >
            {({ order }: { order: string[] }) => children(order)}
        </parts.Root>
    );
}

/** The keys that move an item, which every handle of a list points to by `id`, for screen readers alone. */
export function SortableInstructions({ id }: { id: string }) {
    const t = useTranslator();
    return (
        <span id={id} hidden>
            {t('forms.fields.sortable.instructions')}
        </span>
    );
}

/**
 * An item of a `SortableList`, which follows the pointer while it is dragged, and stands out while it is up. `render`
 * draws it as another element, such as a table's row.
 */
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

/** The handle of the item `value`, a button named after the item's `label`, which the press and the keys move. */
export function SortableHandle({
    value,
    label,
    instructions,
    size = 'icon-sm',
    className,
}: {
    value: string;
    label: string;
    /** The id of the list's instructions, which describe the keys. */
    instructions: string;
    /** The button's size: `icon-xs` inside a chip. */
    size?: 'icon-xs' | 'icon-sm';
    className?: string;
}) {
    const t = useTranslator();
    return (
        <parts.Handle
            value={value}
            aria-label={t('forms.fields.sortable.handle', { label })}
            aria-describedby={instructions}
            title={t('forms.fields.sortable.handle', { label })}
            className={cn('cursor-grab touch-none active:cursor-grabbing', className)}
            render={<Button variant="ghost" size={size} />}
        >
            <GripVerticalIcon aria-hidden="true" />
        </parts.Handle>
    );
}
