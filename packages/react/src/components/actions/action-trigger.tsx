import { Link, usePage } from '@inertiajs/react';
import { cn } from 'cn';
import { LoaderCircleIcon } from 'lucide-react';
import type { ComponentProps } from 'react';
import { ActionIcon, actionLabel, builtinName } from '@/components/actions/builtin-actions';
import { textColor } from '@/components/columns/color';
import { Button } from '@/components/ui/button';
import { DropdownMenuItem } from '@/components/ui/dropdown-menu';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import { useTranslator } from '@/lib/i18n';
import { isSafeUrl } from '@/lib/url';
import type { Action, ActionView, RecordActionState } from '@/types';

type TriggerProps = {
    action: Action;
    state: RecordActionState;
    /** How the trigger shows when the action doesn't say: as a link in a table's rows, a button in a page's header. */
    view: ActionView;
    /** Whether the action is running, which disables the trigger and spins its icon. */
    running: boolean;
    /** Runs the action, or opens its modal, from the trigger that the focus returns to. */
    onRun: (trigger: HTMLElement) => void;
    /** Whether the action runs on the selected records, which a built-in action's label tells. */
    bulk?: boolean;
};

/**
 * The trigger of an action that a record shows: a button, a link or an icon button. A URL action is a link to the
 * record's URL. A disabled action stays focusable, so that its tooltip can tell why. An icon button is named by the
 * action's label, which is also its tooltip unless the action sets another.
 */
export function ActionTrigger({ action, state, view: fallback, running, onRun, bulk }: TriggerProps) {
    const { panel } = usePage().props;
    const t = useTranslator();
    const label = actionLabel(action, t, bulk);
    const view = action.view ?? fallback;
    const tooltip = state.tooltip ?? action.tooltip ?? (view === 'iconButton' ? label : undefined);
    const props = {
        variant: view === 'iconButton' ? 'ghost' : view === 'link' ? 'link' : buttonVariant(action),
        size: view === 'iconButton' ? 'icon-sm' : 'sm',
        className: cn(
            view === 'link' && 'h-auto px-0',
            view !== 'button' && action.color && textColor(action.color),
            'data-disabled:cursor-not-allowed data-disabled:opacity-50',
        ),
        'aria-label': view === 'iconButton' ? label : undefined,
    } satisfies ComponentProps<typeof Button>;
    const content = (
        <>
            {running ? <LoaderCircleIcon className="animate-spin" /> : <ActionIcon action={action} />}
            {view !== 'iconButton' && label}
        </>
    );
    const trigger =
        state.url && !state.disabled && !action.inModal ? (
            <Button {...props} nativeButton={false} render={link(state.url, action, panel.path)}>
                {content}
            </Button>
        ) : (
            <Button
                {...props}
                disabled={state.disabled === true || running}
                focusableWhenDisabled
                aria-busy={running || undefined}
                onClick={(event) => onRun(event.currentTarget)}
            >
                {content}
            </Button>
        );
    if (!tooltip) return trigger;
    return (
        <Tooltip>
            <TooltipTrigger render={trigger} />
            <TooltipContent>{tooltip}</TooltipContent>
        </Tooltip>
    );
}

type MenuItemProps = Omit<TriggerProps, 'view' | 'onRun'> & {
    /** Runs the action, or opens its modal. The menu closes, so the focus returns to its trigger. */
    onRun: () => void;
};

/** An action in a group's menu. A disabled one shows why under its label. */
export function ActionMenuItem({ action, state, running, onRun, bulk }: MenuItemProps) {
    const { panel } = usePage().props;
    const t = useTranslator();
    const content = (
        <>
            {running ? <LoaderCircleIcon className="animate-spin" /> : <ActionIcon action={action} />}
            <span className="flex flex-col">
                {actionLabel(action, t, bulk)}
                {state.disabled && state.tooltip && (
                    <span className="text-xs text-muted-foreground">{state.tooltip}</span>
                )}
            </span>
        </>
    );
    const variant = action.color === 'danger' ? 'destructive' : 'default';
    if (state.url && !state.disabled && !action.inModal)
        return (
            <DropdownMenuItem variant={variant} render={link(state.url, action, panel.path)}>
                {content}
            </DropdownMenuItem>
        );
    return (
        <DropdownMenuItem variant={variant} disabled={state.disabled === true || running} onClick={onRun}>
            {content}
        </DropdownMenuItem>
    );
}

/**
 * The link of a URL action to `url`. A URL into the panel that stays in the tab is an Inertia link; any other is a plain
 * link, and one in a new tab gets no access to the panel's window. A URL that could run script links nowhere.
 */
function link(url: string, action: Action, panelPath: string) {
    if (!isSafeUrl(url)) return <a />;
    if (action.shouldOpenUrlInNewTab) return <a href={url} target="_blank" rel="noopener noreferrer" />;
    // A built-in action's page is the panel's, at the path of the URL that the application's own URL builds.
    if (builtinName(action)) return <Link href={pathOf(url)} />;
    return isPanelUrl(url, panelPath) ? <Link href={url} /> : <a href={url} />;
}

/** A URL's path and query, relative or absolute, on the page's origin. */
export function pathOf(url: string) {
    const target = new URL(url, window.location.href);
    return target.pathname + target.search;
}

/** Whether `url`, relative or absolute, leads to a page of the panel at `panelPath` on the page's origin. */
export function isPanelUrl(url: string, panelPath: string) {
    const target = new URL(url, window.location.href);
    return (
        target.origin === window.location.origin &&
        (target.pathname === panelPath || target.pathname.startsWith(`${panelPath}/`))
    );
}

/** A button's variant for the action's color: a danger action is destructive. */
function buttonVariant(action: Action) {
    return action.color === 'danger' ? 'destructive' : 'outline';
}
