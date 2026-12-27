import { useId, type ReactNode } from 'react';
import {
    SortableButtons,
    SortableHandle,
    SortableInstructions,
    SortableItem,
    SortableList,
} from '@/components/fields/sortable';
import { ChipRemove } from '@/components/patterns/chip-remove';
import { ComboboxChip, ComboboxValue } from '@/components/ui/combobox';
import { cn } from '@/lib/cn';

// A chip that reorders takes the inset of the registry's own.
export const CHIPS_BOX = 'has-data-[slot=sortable-item]:px-1';

// The chips of what a multiple combobox holds. `onReorder` gives each a handle, which the pointer drags and the keyboard
// moves, and `buttons` two arrows, for who can use neither.
export function ValueChips({
    nameOf,
    removeLabel,
    onReorder,
    buttons = false,
    className,
    suppressHydrationWarning,
    children: contentOf = nameOf,
}: {
    nameOf: (key: string) => string;
    // Nothing for a chip that stays.
    removeLabel?: (name: string) => string;
    onReorder?: (keys: string[]) => void;
    buttons?: boolean;
    className?: string;
    suppressHydrationWarning?: boolean;
    children?: (key: string) => ReactNode;
}) {
    const instructions = useId();
    const chip = (key: string) => {
        const name = nameOf(key);
        return (
            <ComboboxChip
                key={key}
                value={key}
                showRemove={false}
                className={cn('max-w-full min-w-0', className, onReorder && 'ps-0')}
                suppressHydrationWarning={suppressHydrationWarning}
                render={onReorder ? <SortableItem value={key} /> : undefined}
            >
                {onReorder && <SortableHandle value={key} label={name} instructions={instructions} size="xs" />}
                <span className="min-w-0 truncate">
                    <bdi>{contentOf(key)}</bdi>
                </span>
                {onReorder && buttons && <SortableButtons value={key} label={name} inline />}
                {removeLabel && <ChipRemove label={removeLabel(name)} />}
            </ComboboxChip>
        );
    };

    return (
        <>
            <ComboboxValue>
                {(chosen: string[]) =>
                    onReorder ? (
                        <SortableList keys={chosen} onReorder={onReorder} orientation="grid" className="contents">
                            {(order) => order.map(chip)}
                        </SortableList>
                    ) : (
                        chosen.map(chip)
                    )
                }
            </ComboboxValue>
            {onReorder && <SortableInstructions id={instructions} />}
        </>
    );
}
