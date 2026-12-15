import type { Action, ActionGroup, ActionItem, DropdownPlacement, RecordActionState, Width } from '@halogenhq/core';
import { MoreHorizontalIcon } from 'lucide-react';
import { Fragment, use, useRef, useState } from 'react';
import { ActionMenuItem, ActionTrigger, PopupContainer, TriggerContent } from '@/components/actions/action-trigger';
import { builtinName } from '@/components/actions/builtin-actions';
import { Icon } from '@/components/icon';
import { ActionButton } from '@/components/patterns/action-button';
import { ButtonGroup } from '@/components/ui/button-group';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuGroup,
    DropdownMenuLabel,
    DropdownMenuSeparator,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

type Props = {
    group: ActionGroup;
    states: Record<string, RecordActionState>;
    running?: string;
    // A modal that the action opens returns the focus to `trigger`.
    onRun: (action: Action, trigger: HTMLElement | null) => void;
    bulk?: boolean;
    joined?: boolean;
    // A place that is a line of text, as a record's card, keeps the triggers that high.
    inline?: boolean;
};

export function actionsOf(items: ActionItem[]): Action[] {
    return items.flatMap((item) => ('group' in item ? actionsOf(item.group) : [item]));
}

const WIDTHS: Record<Width, string> = {
    sm: 'w-sm!',
    md: 'w-md!',
    lg: 'w-lg!',
    xl: 'w-xl!',
    '2xl': 'w-2xl!',
    '3xl': 'w-3xl!',
    '4xl': 'w-4xl!',
    '5xl': 'w-5xl!',
    '6xl': 'w-6xl!',
    '7xl': 'w-7xl!',
    full: 'w-(--available-width)!',
};

function position(placement: DropdownPlacement | null | undefined) {
    const [side, align = 'center'] = (placement ?? 'bottom-end').split('-') as [
        'top' | 'bottom' | 'left' | 'right',
        'start' | 'end' | 'center' | undefined,
    ];
    return { side, align };
}

export function ActionGroupMenu(props: Props) {
    if (!actionsOf(props.group.group).some((action) => props.states[action.name])) return null;
    return props.group.buttonGroup ? <ActionButtonGroup {...props} /> : <Menu {...props} />;
}

// Each section is a menu of its own at the row's end. The tooltips and menus render beside the row, so that its corners
// stay its first and last buttons'.
function ActionButtonGroup({ group, states, running, onRun, bulk, inline }: Props) {
    const [container, setContainer] = useState<HTMLElement | null>(null);
    return (
        <>
            <PopupContainer value={container}>
                <ButtonGroup>
                    {group.group.map((item) =>
                        'group' in item ? (
                            <ActionGroupMenu
                                key={sectionKey(item)}
                                group={item}
                                states={states}
                                running={running}
                                onRun={onRun}
                                bulk={bulk}
                                joined
                                inline={inline}
                            />
                        ) : (
                            states[item.name] && (
                                <ActionTrigger
                                    key={item.name}
                                    action={{ outlined: group.outlined, size: group.size, ...item }}
                                    state={states[item.name]}
                                    view="button"
                                    running={running === item.name}
                                    onRun={(trigger) => onRun(item, trigger)}
                                    bulk={bulk}
                                    joined
                                    inline={inline}
                                />
                            )
                        ),
                    )}
                </ButtonGroup>
            </PopupContainer>
            <span ref={setContainer} className="contents" />
        </>
    );
}

// From the actions it holds, which keep their names wherever the section moves.
function sectionKey(section: ActionGroup) {
    return actionsOf(section.group)
        .map((action) => action.name)
        .join(' ');
}

function Menu({ group, states, running, onRun, bulk, joined, inline }: Props) {
    const t = useTranslator();
    const container = use(PopupContainer) ?? undefined;
    const trigger = useRef<HTMLButtonElement>(null);
    const view = group.view ?? (bulk ? 'button' : 'iconButton');
    const label = group.label ?? t(bulk ? 'table.actions.open_bulk' : 'table.actions.open');
    const icon = group.icon ? <Icon name={group.icon} /> : view === 'iconButton' && <MoreHorizontalIcon />;
    const button = (
        <ActionButton
            view={view}
            size={group.size}
            color={group.color}
            outlined={group.outlined}
            joined={joined}
            inline={inline}
            aria-label={view === 'iconButton' || group.labeledFrom ? label : undefined}
        >
            <TriggerContent view={view} style={group} label={label} icon={icon} />
        </ActionButton>
    );
    // An icon button shows the group's own label or tooltip as its tooltip; the default "Open actions" needs none.
    const tooltip = group.tooltip ?? (view === 'iconButton' ? group.label : undefined);
    const menuTrigger = <DropdownMenuTrigger ref={trigger} render={button} />;
    const run = (action: Action) => onRun(action, trigger.current);
    return (
        <DropdownMenu>
            {tooltip ? (
                <Tooltip>
                    <TooltipTrigger render={menuTrigger} />
                    <TooltipContent container={container}>{tooltip}</TooltipContent>
                </Tooltip>
            ) : (
                menuTrigger
            )}
            <DropdownMenuContent
                {...position(group.dropdownPlacement)}
                container={container}
                // As wide as its longest label, rather than as its trigger, unless the group sets its width, and
                // aligned at the start, whatever the cell it opens from aligns, so its sections' labels line up with
                // their items.
                className={cn('text-start', group.dropdownWidth ? WIDTHS[group.dropdownWidth] : 'w-max!')}
                style={
                    group.maxHeight ? { maxHeight: `min(${group.maxHeight}px, var(--available-height))` } : undefined
                }
            >
                <MenuItems items={group.group} states={states} running={running} onRun={run} bulk={bulk} />
            </DropdownMenuContent>
        </DropdownMenu>
    );
}

type ItemsProps = Omit<Props, 'group' | 'onRun'> & { items: ActionItem[]; onRun: (action: Action) => void };

export function MenuItems({ items, states, running, onRun, bulk }: ItemsProps) {
    const shown = items.filter((item) =>
        'group' in item ? actionsOf(item.group).some((action) => states[action.name]) : states[item.name],
    );
    return shown.map((item, index) =>
        'group' in item ? (
            <Fragment key={sectionKey(item)}>
                {index > 0 && <DropdownMenuSeparator />}
                <DropdownMenuGroup>
                    {item.label && <DropdownMenuLabel>{item.label}</DropdownMenuLabel>}
                    <MenuItems items={item.group} states={states} running={running} onRun={onRun} bulk={bulk} />
                </DropdownMenuGroup>
                {index < shown.length - 1 && !('group' in shown[index + 1]) && <DropdownMenuSeparator />}
            </Fragment>
        ) : (
            <Fragment key={item.name}>
                {index > 0 && builtinName(item) === 'delete' && !('group' in shown[index - 1]) && (
                    <DropdownMenuSeparator />
                )}
                <ActionMenuItem
                    action={item}
                    state={states[item.name]}
                    running={running === item.name}
                    bulk={bulk}
                    onRun={() => onRun(item)}
                />
            </Fragment>
        ),
    );
}
