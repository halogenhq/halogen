import { cn } from 'cn';
import { MoreHorizontalIcon } from 'lucide-react';
import { Fragment, useRef } from 'react';
import { ActionMenuItem } from '@/components/actions/action-trigger';
import { builtinName } from '@/components/actions/builtin-actions';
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
    /** Whether the actions run on the selected records: the menu is then a "Bulk actions" button. */
    bulk?: boolean;
};

/**
 * A group's actions in a dropdown menu. Its trigger is an icon button named "Open actions", or for bulk actions a
 * "Bulk actions" button, unless the group sets its label, icon or view. The built-in Delete is set apart from the
 * actions before it. A menu with nothing to offer isn't shown.
 */
export function ActionGroupMenu({ group, actions, states, running, onRun, bulk }: Props) {
    const t = useTranslator();
    const trigger = useRef<HTMLButtonElement>(null);
    if (actions.length === 0) return null;

    const view = group.view ?? (bulk ? 'button' : 'iconButton');
    const label = group.label ?? t(bulk ? 'table.actions.open_bulk' : 'table.actions.open');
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
                {actions.map((action, index) => (
                    <Fragment key={action.name}>
                        {index > 0 && builtinName(action) === 'delete' && <DropdownMenuSeparator />}
                        <ActionMenuItem
                            action={action}
                            state={states[action.name]}
                            running={running === action.name}
                            bulk={bulk}
                            onRun={() => onRun(action, trigger.current)}
                        />
                    </Fragment>
                ))}
            </DropdownMenuContent>
        </DropdownMenu>
    );
}
