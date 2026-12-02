import { cn } from 'cn';
import { MoreHorizontalIcon } from 'lucide-react';
import { useRef, type ReactNode } from 'react';
import { ActionMenuItem } from '@/components/actions/action-trigger';
import { textColor } from '@/components/columns/color';
import { Icon } from '@/components/icon';
import { Button } from '@/components/ui/button';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuSeparator,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import { useTranslator } from '@/lib/i18n';
import type { Action, ActionGroup, RecordActionState } from '@/types';

type Props = {
    group: ActionGroup;
    /** The group's actions that the record shows. */
    actions: Action[];
    states: Record<string, RecordActionState>;
    /** The name of the action that is running, if any. */
    running?: string;
    /** Runs an action, or opens its modal, which returns the focus to the menu's trigger. */
    onRun: (action: Action, trigger: HTMLElement | null) => void;
    /** Items that follow the actions, such as the row's Edit and Delete, given the menu's trigger. */
    extra?: (trigger: () => HTMLElement | null) => ReactNode;
};

/**
 * A group's actions in a dropdown menu. Its trigger is an icon button named "Open actions" unless the group sets its
 * label, icon or view. A menu with nothing to offer isn't shown.
 */
export function ActionGroupMenu({ group, actions, states, running, onRun, extra }: Props) {
    const t = useTranslator();
    const trigger = useRef<HTMLButtonElement>(null);
    const extraItems = extra?.(() => trigger.current);
    if (actions.length === 0 && !extraItems) return null;

    const view = group.view ?? 'iconButton';
    const label = group.label ?? t('table.actions.open');
    const icon = group.icon ? <Icon name={group.icon} /> : view === 'iconButton' && <MoreHorizontalIcon />;
    const button = (
        <Button
            variant={view === 'iconButton' ? 'ghost' : view === 'link' ? 'link' : 'outline'}
            size={view === 'iconButton' ? 'icon-sm' : 'sm'}
            className={cn(view === 'link' && 'h-auto px-0', view !== 'button' && group.color && textColor(group.color))}
            aria-label={view === 'iconButton' ? label : undefined}
        >
            {icon}
            {view !== 'iconButton' && label}
        </Button>
    );
    // An icon button shows the group's own label or tooltip as its tooltip; the default "Open actions" needs none.
    const tooltip = group.tooltip ?? (view === 'iconButton' ? group.label : undefined);
    const menuTrigger = <DropdownMenuTrigger ref={trigger} render={button} />;
    return (
        <DropdownMenu>
            {tooltip ? (
                <Tooltip>
                    <TooltipTrigger render={menuTrigger} />
                    <TooltipContent>{tooltip}</TooltipContent>
                </Tooltip>
            ) : (
                menuTrigger
            )}
            {/* As wide as its longest label, rather than as its trigger. */}
            <DropdownMenuContent align="end" className="w-max!">
                {actions.map((action) => (
                    <ActionMenuItem
                        key={action.name}
                        action={action}
                        state={states[action.name]}
                        running={running === action.name}
                        onRun={() => onRun(action, trigger.current)}
                    />
                ))}
                {actions.length > 0 && extraItems && <DropdownMenuSeparator />}
                {extraItems}
            </DropdownMenuContent>
        </DropdownMenu>
    );
}
