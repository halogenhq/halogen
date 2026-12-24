import { colorClass, type ActionGroup } from '@halogenhq/core';
import type { BoardLane } from '@halogenhq/core/board';
import { createMenuController, type MenuController } from '@ui-sdk/react/menu';
import { MoreHorizontalIcon } from 'lucide-react';
import { use, useRef, type RefObject } from 'react';
import { Icon } from '@/components/icon';
import { Button } from '@/components/patterns/button';
import { RowsContext, type RowState } from '@/components/table/data-table-cells';
import { isSelecting } from '@/components/table/selection-strip';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuGroup,
    DropdownMenuItem,
    DropdownMenuRadioGroup,
    DropdownMenuRadioItem,
    DropdownMenuSeparator,
    DropdownMenuSub,
    DropdownMenuSubContent,
    DropdownMenuSubTrigger,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

type Target = { key: string; trigger: RefObject<HTMLButtonElement | null> };
export type CardMenuController = MenuController<Target>;
export const createCardMenu = (): CardMenuController => createMenuController<Target>();

type TriggerProps = {
    state: RowState;
    controller: CardMenuController;
    // Whether the menu would hold Select alone, which only a finger is offered, until a card is selected.
    selectsOnly: boolean;
};

export function CardMenuTrigger({ state, controller, selectsOnly }: TriggerProps) {
    const t = useTranslator();
    const trigger = useRef<HTMLButtonElement>(null);
    return (
        <DropdownMenuTrigger
            ref={trigger}
            controller={controller}
            payload={{ key: state.key, trigger }}
            render={
                <Button
                    variant="ghost"
                    size="icon-xs"
                    aria-label={t('table.actions.open_for', { title: state.title })}
                    className={cn(selectsOnly && 'group-data-selecting/board:invisible pointer-fine:hidden')}
                />
            }
        >
            <MoreHorizontalIcon aria-hidden="true" className="size-4" />
        </DropdownMenuTrigger>
    );
}

type Props = {
    controller: CardMenuController;
    // A phone's window shows it as a bottom sheet, where the columns take the menu's place.
    sheet: boolean;
    cards: Map<string, RowState>;
    // Every action of a record.
    actions: ActionGroup;
    // Every column, those that a filter hides too.
    lanes: BoardLane[];
    laneOf: (state: RowState) => string;
    canMove: (state: RowState) => boolean;
    onMove: (key: string, to: string) => void;
};

// One menu for the board, which each card's trigger opens on its own record: its actions, and what a drag does for a
// user who can't drag.
export function CardMenu({ controller, sheet, cards, actions, lanes, laneOf, canMove, onMove }: Props) {
    const rows = use(RowsContext)!;
    const t = useTranslator();
    return (
        <DropdownMenu controller={controller} presentation={sheet ? 'sheet' : 'popover'}>
            <DropdownMenuContent
                align="end"
                className="responsive-dialog data-[presentation=popover]:w-max! text-start"
            >
                {({ payload }) => {
                    const { key, trigger } = (payload ?? {}) as Partial<Target>;
                    const state = key === undefined ? undefined : cards.get(key);
                    if (!state || !trigger) return null;
                    const hasActions = Object.keys(state.actions).length > 0;
                    // Once a card is selected, each has its checkbox.
                    const selects =
                        state.canSelect &&
                        matchMedia('(pointer: coarse)').matches &&
                        !isSelecting(rows.selection.getSnapshot());
                    return (
                        <>
                            {(selects || canMove(state)) && (
                                <DropdownMenuGroup>
                                    {selects && (
                                        <DropdownMenuItem onSelect={() => rows.selection.toggleRow(state.key)}>
                                            {t('table.board.select')}
                                        </DropdownMenuItem>
                                    )}
                                    {canMove(state) && (
                                        <DropdownMenuSub>
                                            <DropdownMenuSubTrigger
                                                className={cn(sheet && 'data-open:[&>svg]:rotate-90!')}
                                            >
                                                {t('table.board.move_to')}
                                            </DropdownMenuSubTrigger>
                                            <DropdownMenuSubContent className="responsive-dialog data-[presentation=sheet]:p-0 data-[presentation=sheet]:shadow-none data-[presentation=sheet]:ring-0">
                                                <DropdownMenuRadioGroup
                                                    value={laneOf(state)}
                                                    onValueChange={(to) => onMove(state.key, String(to))}
                                                >
                                                    {lanes.map((lane) => (
                                                        <DropdownMenuRadioItem
                                                            key={lane.key}
                                                            value={lane.key}
                                                            closeOnSelect
                                                        >
                                                            {lane.icon && (
                                                                <Icon
                                                                    name={lane.icon}
                                                                    aria-hidden="true"
                                                                    className={cn(
                                                                        'size-4 shrink-0',
                                                                        colorClass(lane.color ?? 'gray', 'text'),
                                                                    )}
                                                                />
                                                            )}
                                                            {lane.label ?? t('table.board.blank')}
                                                        </DropdownMenuRadioItem>
                                                    ))}
                                                </DropdownMenuRadioGroup>
                                            </DropdownMenuSubContent>
                                        </DropdownMenuSub>
                                    )}
                                </DropdownMenuGroup>
                            )}
                            {hasActions && (selects || canMove(state)) && <DropdownMenuSeparator />}
                            {hasActions && rows.menuItems(state, actions, trigger)}
                        </>
                    );
                }}
            </DropdownMenuContent>
        </DropdownMenu>
    );
}
