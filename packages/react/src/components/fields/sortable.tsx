import { sortable, sortableMessage, type SortableOptions } from '@halogenhq/core/sortable';
import { createParts, type PartProps } from '@ui-sdk/react/primitive';
import { ArrowDownIcon, ArrowLeftIcon, ArrowRightIcon, ArrowUpIcon, GripVerticalIcon } from 'lucide-react';
import type { ReactNode } from 'react';
import { NameTip } from '@/components/patterns/tip';
import { Button, type ButtonSize } from '@/components/patterns/button';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

const parts = createParts(sortable, { root: 'div', item: 'div', handle: 'button', move: 'button' });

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

// Moves its item `by` places on a press. `render` draws it, as a button or a menu's item, by whether it can go there.
export const SortableMove = parts.Move;

// They move an item one place each, for who can't drag it. `inline` ones fit in a chip, whose list runs along a line.
export function SortableButtons({ value, label, inline }: { value: string; label: string; inline?: boolean }) {
    const t = useTranslator();
    if (inline)
        return (
            <>
                <MoveButton value={value} by={-1} size="icon-xs" name={t('forms.fields.chips.move_back', { label })}>
                    <ArrowLeftIcon aria-hidden="true" className="rtl:rotate-180" />
                </MoveButton>
                <MoveButton value={value} by={1} size="icon-xs" name={t('forms.fields.chips.move_forward', { label })}>
                    <ArrowRightIcon aria-hidden="true" className="rtl:rotate-180" />
                </MoveButton>
            </>
        );
    return (
        <>
            <MoveButton value={value} by={-1} name={t('forms.fields.sortable.move_up', { label })}>
                <ArrowUpIcon aria-hidden="true" />
            </MoveButton>
            <MoveButton value={value} by={1} name={t('forms.fields.sortable.move_down', { label })}>
                <ArrowDownIcon aria-hidden="true" />
            </MoveButton>
        </>
    );
}

function MoveButton({
    value,
    by,
    name,
    size = 'icon-sm',
    children,
}: {
    value: string;
    by: number;
    name: string;
    size?: ButtonSize;
    children: ReactNode;
}) {
    return (
        <NameTip
            name={name}
            render={
                <SortableMove
                    item={value}
                    by={by}
                    render={(props, { disabled }) => (
                        <Button
                            {...props}
                            type="button"
                            variant="ghost"
                            size={size}
                            disabled={disabled}
                            focusableWhenDisabled
                        />
                    )}
                />
            }
        >
            {children}
        </NameTip>
    );
}
