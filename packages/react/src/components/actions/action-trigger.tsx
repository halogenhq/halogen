import {
    colorClass,
    isSafeUrl,
    type Action,
    type ActionGroup,
    type ActionSize,
    type ActionView,
    type Color,
    type ContainerSize,
    type NavigationBadge,
    type RecordActionState,
} from '@halogenhq/core';
import { Link, usePage } from '@inertiajs/react';
import { clsx, cn } from 'cn';
import { LoaderCircleIcon } from 'lucide-react';
import { createContext, use, useId, type ComponentProps, type ReactNode } from 'react';
import { ActionIcon, actionLabel, builtinName } from '@/components/actions/builtin-actions';
import { Button } from '@/components/ui/button';
import { DropdownMenuItem } from '@/components/ui/dropdown-menu';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import { useTranslator } from '@/lib/i18n';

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
    /** Whether the trigger is joined to others in a button group, which outlines an icon button as it does a button. */
    joined?: boolean;
    /** The label of the model that a built-in create makes, which names its trigger "New :label". */
    modelLabel?: string;
};

/**
 * Where the popups of triggers joined in a button group render: beside the group rather than among its buttons, whose
 * child rules would round and raise the last popup as the group's last button (shadcn-ui/ui#13019).
 */
export const PopupContainer = createContext<HTMLElement | null>(null);

/** How a trigger looks, which an action or a group sets, and a record may change for an action. */
type TriggerStyle = Pick<ActionGroup, 'color' | 'outlined' | 'size' | 'iconPosition' | 'labeledFrom' | 'badge'>;

/** The button's size of each trigger size, with a label and as an icon alone. */
const SIZES: Record<
    ActionSize,
    { label: 'xs' | 'sm' | 'default' | 'lg'; icon: 'icon-xs' | 'icon-sm' | 'icon' | 'icon-lg' }
> = {
    xs: { label: 'xs', icon: 'icon-xs' },
    sm: { label: 'sm', icon: 'icon-sm' },
    md: { label: 'default', icon: 'icon' },
    lg: { label: 'lg', icon: 'icon-lg' },
};

/** The classes that show a label from a size of the trigger's container up, and hide it in a narrower one. */
const LABELED_FROM: Record<ContainerSize, string> = {
    xs: 'hidden @xs:inline',
    sm: 'hidden @sm:inline',
    md: 'hidden @md:inline',
    lg: 'hidden @lg:inline',
    xl: 'hidden @xl:inline',
    '2xl': 'hidden @2xl:inline',
    '3xl': 'hidden @3xl:inline',
    '4xl': 'hidden @4xl:inline',
    '5xl': 'hidden @5xl:inline',
    '6xl': 'hidden @6xl:inline',
    '7xl': 'hidden @7xl:inline',
};

/** `action` as `state` shows it on its record: with the record's own label, icon, color and badge. */
function onRecord(action: Action, state: RecordActionState | undefined): Action {
    if (!state) return action;
    return {
        ...action,
        label: state.label ?? action.label,
        icon: state.icon ?? action.icon,
        color: state.color ?? action.color,
        badge: state.badge ?? action.badge,
    };
}

/** A trigger's frozen CSS hooks: the variant it is drawn as, and the color it is drawn in, when it has one. */
type ButtonHooks = {
    'data-halogen-button': 'solid' | 'outline' | 'link' | 'icon' | 'badge';
    'data-halogen-color': Color | undefined;
};

/**
 * The props of a trigger's `Button` that show `view` in `style`, through the panel's tokens: a button with a color is
 * filled with it, or outlined in it, and one without is outlined on the card; a link takes the color's text, or the
 * primary's, and an icon button the color as its text's, unless `joined` outlines it in the color as a button; a badge
 * is tinted with it, as a status badge is. The frozen hooks name the variant and the color, which a theme restyles.
 */
export function triggerButton(
    view: ActionView,
    style: TriggerStyle,
    label: string,
    joined = false,
): ComponentProps<typeof Button> & ButtonHooks {
    const size = SIZES[style.size ?? 'sm'];
    const color = style.color ?? undefined;
    const disabled = 'data-disabled:cursor-not-allowed data-disabled:opacity-50';
    const named = view === 'iconButton' || style.labeledFrom ? label : undefined;
    switch (view) {
        case 'button':
            return {
                variant: color && !style.outlined ? 'default' : 'outline',
                size: size.label,
                className: cn(color ? colorClass(color, style.outlined ? 'outline' : 'solid') : 'bg-card', disabled),
                'aria-label': named,
                'data-halogen-button': color && !style.outlined ? 'solid' : 'outline',
                'data-halogen-color': color,
            };
        // A link keeps its size's height, so that the tooltip of one whose label hides, sliding in from over its icon,
        // never takes the press meant for it.
        case 'link':
            return {
                variant: 'link',
                size: size.label,
                className: cn('px-0', colorClass(color ?? 'primary', 'text'), disabled),
                'aria-label': named,
                'data-halogen-button': 'link',
                'data-halogen-color': color ?? 'primary',
            };
        case 'iconButton':
            return joined
                ? {
                      variant: 'outline',
                      size: size.icon,
                      className: cn(color ? colorClass(color, 'outline') : 'bg-card', disabled),
                      'aria-label': named,
                      'data-halogen-button': 'icon',
                      'data-halogen-color': color,
                  }
                : {
                      variant: 'ghost',
                      size: size.icon,
                      className: cn(color && colorClass(color, 'text'), disabled),
                      'aria-label': named,
                      'data-halogen-button': 'icon',
                      'data-halogen-color': color,
                  };
        case 'badge':
            return {
                variant: 'ghost',
                size: 'xs',
                className: cn(
                    'h-5 rounded-sm px-1.5 hover:ring-1 hover:ring-current/30 aria-expanded:ring-1',
                    colorClass(color ?? 'gray', 'subtle'),
                    style.outlined && 'border-current bg-card',
                    disabled,
                ),
                'aria-label': named,
                'data-halogen-button': 'badge',
                'data-halogen-color': color ?? 'gray',
            };
    }
}

/**
 * What a trigger shows: its icon, before or after its label, the label unless the trigger is an icon button, or only
 * once its container is as wide as `labeledFrom`, and its count badge on the corner, or after the label of a badge,
 * whose corner badge would cover it.
 */
export function TriggerContent({
    view,
    style,
    label,
    icon,
    running,
}: {
    view: ActionView;
    style: TriggerStyle;
    label: string;
    icon: ReactNode;
    running?: boolean;
}) {
    const shownIcon = running ? <LoaderCircleIcon className="animate-spin" /> : icon;
    const text =
        view === 'iconButton' ? null : (
            <span className={cn(style.labeledFrom && shownIcon ? LABELED_FROM[style.labeledFrom] : undefined)}>
                {label}
            </span>
        );
    return (
        <>
            {style.iconPosition === 'after' ? (
                <>
                    {text}
                    {shownIcon}
                </>
            ) : (
                <>
                    {shownIcon}
                    {text}
                </>
            )}
            {style.badge && <CountBadge badge={style.badge} inline={view === 'badge'} />}
        </>
    );
}

// Ringed by the card on the corner, so that it holds over any trigger.
function CountBadge({ badge, inline }: { badge: NavigationBadge; inline: boolean }) {
    return (
        <span
            // Joined rather than merged, which would take `text-count`, a size, for a color that the tint's text overrides.
            className={clsx(
                'pointer-events-none inline-flex h-4 min-w-4 items-center justify-center rounded-full px-1 text-count tabular-nums',
                !inline && 'absolute -end-1.5 -top-1.5 ring-2 ring-card',
                colorClass(badge.color ?? 'primary', 'subtle'),
            )}
            title={badge.tooltip ?? undefined}
        >
            {badge.label}
            {badge.tooltip && <span className="sr-only"> {badge.tooltip}</span>}
        </span>
    );
}

/**
 * The trigger of an action that a record shows: a button, a link, an icon button or a badge, with the record's own
 * label, icon and color. A URL action is a link to the record's URL. An icon button is named by the action's label,
 * which is also its tooltip unless the action sets another.
 *
 * A disabled action stays focusable and tells why, as its description for a screen reader, and in a popover that a
 * hover, a tap or Enter opens, since a touch screen shows no tooltip.
 */
export function ActionTrigger({
    action: schema,
    state,
    view: fallback,
    running,
    onRun,
    bulk,
    joined,
    modelLabel,
}: TriggerProps) {
    const { panel } = usePage().props;
    const t = useTranslator();
    const container = use(PopupContainer) ?? undefined;
    const action = onRecord(schema, state);
    const label = actionLabel(action, t, bulk, modelLabel);
    const view = action.view ?? fallback;
    // An icon whose label hides, as an icon button's or a narrow container's, shows the label as its tooltip.
    const tooltip =
        state.tooltip ?? action.tooltip ?? (view === 'iconButton' || action.labeledFrom ? label : undefined);
    const props = triggerButton(view, action, label, joined);
    const content = (
        <TriggerContent
            view={view}
            style={action}
            label={label}
            icon={<ActionIcon action={action} />}
            running={running}
        />
    );
    const reason = state.disabled ? (state.tooltip ?? action.tooltip) : undefined;
    if (reason) return <DisabledTrigger button={props} content={content} reason={reason} container={container} />;
    const trigger =
        state.url && !state.disabled && !action.inModal ? (
            <Button {...props} render={link(state.url, action, panel.path)}>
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
            <TooltipContent container={container}>{tooltip}</TooltipContent>
        </Tooltip>
    );
}

/** How long a pointer rests on a disabled trigger before its reason shows, in milliseconds, as a tooltip's. */
const REASON_DELAY = 600;

/**
 * A disabled action's trigger, which runs nothing: it says why it is disabled through `aria-describedby`, and in a
 * popover that opens on hover, as a tooltip would, and on a tap or a press of Enter or Space.
 */
export function DisabledTrigger({
    button,
    content,
    reason,
    container,
}: {
    button: ComponentProps<typeof Button>;
    content: ReactNode;
    reason: string;
    container?: HTMLElement;
}) {
    const id = useId();
    return (
        <Popover openOnHover delay={REASON_DELAY}>
            <PopoverTrigger
                render={
                    <Button
                        {...button}
                        aria-disabled
                        aria-describedby={id}
                        className={cn(button.className, 'cursor-not-allowed opacity-50')}
                    />
                }
            >
                {content}
            </PopoverTrigger>
            <span id={id} hidden>
                {reason}
            </span>
            <PopoverContent
                side="top"
                initialFocus="none"
                container={container}
                className="w-auto max-w-xs px-2 py-1 text-xs"
            >
                {reason}
            </PopoverContent>
        </Popover>
    );
}

type MenuItemProps = Omit<TriggerProps, 'view' | 'onRun'> & {
    /** Runs the action, or opens its modal. The menu closes, so the focus returns to its trigger. */
    onRun: () => void;
};

/**
 * An action in a group's menu, with the record's own label, icon and color: a danger action reads as destructive, and
 * any other color tints its text. A disabled one shows why under its label, and a count badge ends the item.
 */
export function ActionMenuItem({ action: schema, state, running, onRun, bulk }: MenuItemProps) {
    const { panel } = usePage().props;
    const t = useTranslator();
    const action = onRecord(schema, state);
    const content = (
        <>
            {running ? <LoaderCircleIcon className="animate-spin" /> : <ActionIcon action={action} />}
            <span className="flex flex-col">
                {actionLabel(action, t, bulk)}
                {state.disabled && state.tooltip && (
                    <span className="text-xs text-muted-foreground">{state.tooltip}</span>
                )}
            </span>
            {action.badge && (
                <span
                    className={cn(
                        'ms-auto inline-flex h-5 items-center rounded-sm px-1.5 text-xs font-medium tabular-nums',
                        colorClass(action.badge.color ?? 'primary', 'subtle'),
                    )}
                >
                    {action.badge.label}
                </span>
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
            onSelect={onRun}
        >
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
