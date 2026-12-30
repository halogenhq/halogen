import {
    builtinName,
    colorClass,
    isSafeUrl,
    type Action,
    type ActionGroup,
    type ActionView,
    type NavigationBadge,
    type RecordActionState,
    isPanelUrl,
    pathOf,
} from '@halogenhq/core';
import { actionLabel, onRecord, LABELED_FROM, triggerLook } from '@halogenhq/core/action-items';
import { Link } from '@inertiajs/react';
import { createContext, use, type ReactNode } from 'react';
import { startsAction } from '@/components/actions/action-chunks';
import { StatusBadge } from '@/components/patterns/status-badge';
import { ActionIcon } from '@/components/actions/builtin-actions';
import { ActionButton, type ActionButtonProps } from '@/components/patterns/action-button';
import { Spinner } from '@/components/patterns/spinner';
import { Reason, Tip } from '@/components/patterns/tip';
import { DropdownMenuItem } from '@/components/ui/dropdown-menu';
import { useActionBadge } from '@/hooks/use-action-badge';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';

type TriggerProps = {
    action: Action;
    state: RecordActionState;
    // What the place draws when the action sets no view: a link in a table's rows, a button in a page's header.
    view: ActionView;
    running: boolean;
    // The trigger is where the focus returns once the action's modal closes.
    onRun: (trigger: HTMLElement) => void;
    bulk?: boolean;
    // The model a built-in create makes, which names the trigger "New :label".
    modelLabel?: string;
} & Place;

type Place = {
    joined?: boolean;
    // A line of text, as a record's card or an entry's suffix, which the trigger keeps to.
    inline?: boolean;
    // A field's hint, whose line of text a link joins as a link, where a ghost button would read as a second label.
    hint?: boolean;
};

// A joined group's popups render beside it: its child rules would round the last popup as its last button
// (shadcn-ui/ui#13019).
export const PopupContainer = createContext<HTMLElement | null>(null);

type TriggerStyle = Pick<ActionGroup, 'color' | 'outlined' | 'size' | 'iconPosition' | 'labeledFrom' | 'badge'>;

export function TriggerContent({
    view,
    style,
    label,
    icon,
    badge,
}: {
    view: ActionView;
    style: TriggerStyle;
    label: string;
    icon: ReactNode;
    // In place of the style's.
    badge?: ReactNode;
}) {
    const text =
        view === 'iconButton' ? null : (
            <span
                className={cn(
                    view === 'button' && 'truncate',
                    style.labeledFrom && icon && LABELED_FROM[style.labeledFrom],
                )}
            >
                {label}
            </span>
        );
    return (
        <>
            {style.iconPosition === 'after' ? (
                <>
                    {text}
                    {icon}
                </>
            ) : (
                <>
                    {icon}
                    {text}
                </>
            )}
            {badge ?? (style.badge && <CountBadge badge={style.badge} inline={view !== 'iconButton'} />)}
        </>
    );
}

// A labelled trigger's count follows its label inside it, as a navigation item's does. An icon button has no room for
// it, so its count sits on the corner, ringed by the card to hold over the button.
function CountBadge({ badge, inline, className }: { badge: NavigationBadge; inline: boolean; className?: string }) {
    return (
        <span
            className={cn(
                'pointer-events-none inline-flex h-4 min-w-4 items-center justify-center rounded-full px-1 text-xs font-medium tabular-nums',
                !inline && 'absolute -end-1.5 -top-1.5 ring-2 ring-card',
                colorClass(badge.color ?? 'primary', 'subtle'),
                className,
            )}
        >
            {badge.label}
            {badge.tooltip && <span className="sr-only"> {badge.tooltip}</span>}
        </span>
    );
}

// A badge that loads after the page has the room of two digits from the start, so the trigger keeps its width as it comes.
function LoadedBadge({ action, inline }: { action: Action; inline: boolean }) {
    const badge = useActionBadge(action);
    if (badge) return <CountBadge badge={badge} inline={inline} className={inline ? 'min-w-6' : undefined} />;
    return badge === undefined && inline ? <span aria-hidden="true" className="h-4 w-6" /> : null;
}

export function ActionTrigger({
    action: schema,
    state,
    view: fallback,
    running,
    onRun,
    bulk,
    joined,
    modelLabel,
    inline,
    hint,
}: TriggerProps) {
    const panel = usePanel();
    const t = useTranslator();
    const container = use(PopupContainer) ?? undefined;
    const { action, view, label, button, hasIcon, iconClass, tooltip, reason } = triggerLook(
        { action: schema, state, view: fallback, bulk, joined, modelLabel, inline, hint },
        t,
    );
    const { class: className, ...look } = button;
    const props: ActionButtonProps = { ...look, className };
    const icon = hasIcon ? <ActionIcon action={action} className={iconClass} /> : null;
    const content = (
        <TriggerContent
            view={view}
            style={action}
            label={label}
            icon={icon}
            badge={action.countBadge ? <LoadedBadge action={action} inline={view !== 'iconButton'} /> : undefined}
        />
    );
    if (reason) return <DisabledTrigger button={props} content={content} reason={reason} container={container} />;
    const trigger =
        state.url && !state.disabled && !action.inModal ? (
            <ActionButton {...props} render={link(state.url, action, panel.path)}>
                {content}
            </ActionButton>
        ) : (
            <ActionButton
                {...props}
                pending={running || undefined}
                disabled={state.disabled === true}
                focusableWhenDisabled
                {...startsAction(schema)}
                onClick={(event) => onRun(event.currentTarget)}
            >
                {content}
            </ActionButton>
        );
    return tooltip ? <Tip text={tooltip} container={container} render={trigger} /> : trigger;
}

// A disabled trigger stays focusable and says why.
export function DisabledTrigger({
    button,
    content,
    reason,
    container,
}: {
    button: ActionButtonProps;
    content: ReactNode;
    reason: string;
    container?: HTMLElement;
}) {
    return (
        <Reason
            text={reason}
            container={container}
            render={
                <ActionButton
                    {...button}
                    aria-disabled
                    className={cn(button.className, 'cursor-not-allowed opacity-50')}
                />
            }
        >
            {content}
        </Reason>
    );
}

function MenuBadge({ badge }: { badge: NavigationBadge }) {
    return (
        <StatusBadge color={badge.color ?? 'primary'} className="ms-auto">
            {badge.label}
        </StatusBadge>
    );
}

function LoadedMenuBadge({ action }: { action: Action }) {
    const badge = useActionBadge(action);
    return badge ? <MenuBadge badge={badge} /> : null;
}

type MenuItemProps = Omit<TriggerProps, 'view' | 'onRun'> & {
    // The menu closes on run, so the focus returns to its trigger.
    onRun: () => void;
};

export function ActionMenuItem({ action: schema, state, running, onRun, bulk }: MenuItemProps) {
    const panel = usePanel();
    const t = useTranslator();
    const action = onRecord(schema, state);
    const content = (
        <>
            {running ? <Spinner /> : <ActionIcon action={action} />}
            <span className="flex flex-col">
                {actionLabel(action, t, bulk)}
                {state.disabled && state.tooltip && (
                    <span className="text-xs text-muted-foreground">{state.tooltip}</span>
                )}
            </span>
            {action.countBadge ? (
                <LoadedMenuBadge action={action} />
            ) : (
                action.badge && <MenuBadge badge={action.badge} />
            )}
        </>
    );
    const variant = action.color === 'danger' ? 'destructive' : 'default';
    const className = action.color && action.color !== 'danger' ? colorClass(action.color, 'text') : undefined;
    if (state.url && !state.disabled && !action.inModal)
        return (
            <DropdownMenuItem variant={variant} className={className} render={link(state.url, action, panel.path)}>
                {content}
            </DropdownMenuItem>
        );
    return (
        <DropdownMenuItem
            variant={variant}
            className={className}
            disabled={state.disabled === true || running}
            {...startsAction(schema)}
            onSelect={onRun}
        >
            {content}
        </DropdownMenuItem>
    );
}

// A link in a new tab gets no access to the panel's window.
function link(url: string, action: Action, panelPath: string) {
    // oxlint-disable-next-line jsx-a11y/anchor-is-valid -- a URL that could run script links nowhere
    if (!isSafeUrl(url)) return <a />;
    if (action.openUrlInNewTab) return <a href={url} target="_blank" rel="noopener noreferrer" />;
    // A built-in action's page is the panel's, at the path of the URL that the application's own URL builds.
    if (builtinName(action)) return <Link href={pathOf(url)} />;
    return isPanelUrl(url, panelPath) ? <Link href={url} /> : <a href={url} />;
}
