import { ArrowLeftIcon, ArrowRightIcon } from 'lucide-react';
import { useId, type ReactNode } from 'react';
import { SortableHandle, SortableInstructions, SortableItem, SortableList } from '@/components/fields/sortable';
import { ChipRemove } from '@/components/patterns/chip-remove';
import { Button } from '@/components/ui/button';
import { ComboboxChip, ComboboxValue } from '@/components/ui/combobox';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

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
    const t = useTranslator();
    const instructions = useId();
    const chip = (key: string, index: number, chosen: string[]) => {
        const name = nameOf(key);
        const move = (to: number) => {
            const next = chosen.filter((other) => other !== key);
            next.splice(to, 0, key);
            onReorder?.(next);
        };
        return (
            <ComboboxChip
                key={key}
                value={key}
                showRemove={false}
                className={cn(className, onReorder && 'ps-0')}
                suppressHydrationWarning={suppressHydrationWarning}
                render={onReorder ? <SortableItem value={key} /> : undefined}
            >
                {onReorder && <SortableHandle value={key} label={name} instructions={instructions} size="icon-xs" />}
                {contentOf(key)}
                {onReorder && buttons && (
                    <>
                        <MoveButton
                            label={t('forms.fields.chips.move_back', { label: name })}
                            end={index === 0}
                            onMove={() => move(index - 1)}
                        >
                            <ArrowLeftIcon aria-hidden="true" className="rtl:rotate-180" />
                        </MoveButton>
                        <MoveButton
                            label={t('forms.fields.chips.move_forward', { label: name })}
                            end={index === chosen.length - 1}
                            onMove={() => move(index + 1)}
                        >
                            <ArrowRightIcon aria-hidden="true" className="rtl:rotate-180" />
                        </MoveButton>
                    </>
                )}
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
                            {(order) => order.map((key) => chip(key, chosen.indexOf(key), chosen))}
                        </SortableList>
                    ) : (
                        chosen.map((key, index) => chip(key, index, chosen))
                    )
                }
            </ComboboxValue>
            {onReorder && <SortableInstructions id={instructions} />}
        </>
    );
}

// Keeps the focus at the end of the list, which a disabled button would drop.
function MoveButton({
    label,
    end,
    onMove,
    children,
}: {
    label: string;
    end: boolean;
    onMove: () => void;
    children: ReactNode;
}) {
    return (
        <Button
            type="button"
            variant="ghost"
            size="icon-xs"
            aria-disabled={end}
            className="aria-disabled:cursor-default aria-disabled:opacity-50"
            aria-label={label}
            onClick={() => !end && onMove()}
        >
            {children}
        </Button>
    );
}
