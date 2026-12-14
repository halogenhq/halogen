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
import { LoaderCircleIcon } from 'lucide-react';
import { createContext, use, useId, type ComponentProps, type ReactNode } from 'react';
import { ActionIcon, actionLabel, builtinName } from '@/components/actions/builtin-actions';
import { controlSurface } from '@/components/fields/control-state';
import { Button } from '@/components/ui/button';
import { DropdownMenuItem } from '@/components/ui/dropdown-menu';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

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

type Size = {
    label: 'xs' | 'sm' | 'default' | 'lg';
    icon: 'icon-xs' | 'icon-sm' | 'icon' | 'icon-lg';
    height?: string;
    square?: string;
};

// The density's token beside the registry's size wins in the stylesheet, so a trigger follows the density and a
// coarse pointer as the controls beside it do.
const SIZES: Record<ActionSize, Size> = {
    xs: { label: 'xs', icon: 'icon-xs' },
    sm: { label: 'sm', icon: 'icon-sm', height: 'h-control-sm', square: 'size-control-sm' },
    md: { label: 'default', icon: 'icon', height: 'h-control', square: 'size-control' },
    lg: { label: 'lg', icon: 'icon-lg', height: 'h-control-lg', square: 'size-control-lg' },
};

// A trigger in a line of text is a row's small one in the registry's extra small box, whose own sizes would shrink its
// text and glyph too.
const LINE: Size = { label: 'sm', icon: 'icon-sm', height: 'h-6', square: 'size-6' };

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

// A built-in's icon stands for its label until the label shows, and then goes.
const ICON_UNTIL: Record<ContainerSize, string> = {
    xs: '@xs:hidden',
    sm: '@sm:hidden',
    md: '@md:hidden',
    lg: '@lg:hidden',
    xl: '@xl:hidden',
    '2xl': '@2xl:hidden',
    '3xl': '@3xl:hidden',
    '4xl': '@4xl:hidden',
    '5xl': '@5xl:hidden',
    '6xl': '@6xl:hidden',
    '7xl': '@7xl:hidden',
};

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

type ButtonHooks = {
    'data-halogen-button': 'solid' | 'outline' | 'link' | 'icon' | 'badge';
    'data-halogen-color': Color | undefined;
};

// A link and an icon button are neutral ghost buttons unless the action gives them a color, which then colors their
// text: color marks what means something, as danger does, rather than every row's action. A joined icon button keeps
// the group's neutral outline, since outlines in two colours meet at its seam. A trigger in a line of text keeps that
// high, and its hit area takes the pointer's target.
export function triggerButton(
    view: ActionView,
    style: TriggerStyle,
    label: string,
    { joined = false, inline = false, hint = false }: Place = {},
): ComponentProps<typeof Button> & ButtonHooks {
    const line = inline || hint;
    const size = line ? LINE : SIZES[style.size ?? 'sm'];
    const color = style.color ?? undefined;
    const shared = cn('data-disabled:cursor-not-allowed data-disabled:opacity-50', line && 'relative hit-area');
    const named = view === 'iconButton' || style.labeledFrom ? label : undefined;
    switch (view) {
        case 'button':
            return {
                variant: color && !style.outlined ? 'default' : 'outline',
                size: size.label,
                className: cn(
                    size.height,
                    color && !style.outlined
                        ? colorClass(color, 'solid')
                        : [controlSurface, color && colorClass(color, 'outline')],
                    shared,
                ),
                'aria-label': named,
                'data-halogen-button': color && !style.outlined ? 'solid' : 'outline',
                'data-halogen-color': color,
            };
        case 'link':
            if (hint)
                return {
                    variant: 'link',
                    className: cn('h-auto p-0', colorClass(color ?? 'primary', 'text'), shared),
                    'aria-label': named,
                    'data-halogen-button': 'link',
                    'data-halogen-color': color,
                };
            return {
                variant: 'ghost',
                size: size.label,
                className: cn(size.height, color && colorClass(color, 'text'), shared),
                'aria-label': named,
                'data-halogen-button': 'link',
                'data-halogen-color': color,
            };
        case 'iconButton':
            return joined
                ? {
                      variant: 'outline',
                      size: size.icon,
                      className: cn(size.square, controlSurface, color && colorClass(color, 'text'), shared),
                      'aria-label': named,
                      'data-halogen-button': 'icon',
                      'data-halogen-color': color,
                  }
                : {
                      variant: 'ghost',
                      size: size.icon,
                      className: cn(size.square, color && colorClass(color, 'text'), shared),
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
                    shared,
                ),
                'aria-label': named,
                'data-halogen-button': 'badge',
                'data-halogen-color': color ?? 'gray',
            };
    }
}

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
            <span className={cn(style.labeledFrom && icon ? LABELED_FROM[style.labeledFrom] : undefined)}>{label}</span>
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
            {style.badge && <CountBadge badge={style.badge} inline={view !== 'iconButton'} />}
        </>
    );
}

// A labelled trigger's count follows its label inside it, as a navigation item's does. An icon button has no room for
// it, so its count sits on the corner, ringed by the card to hold over the button.
function CountBadge({ badge, inline }: { badge: NavigationBadge; inline: boolean }) {
    return (
        <span
            className={cn(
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
    const { panel } = usePage().props;
    const t = useTranslator();
    const container = use(PopupContainer) ?? undefined;
    const shown = onRecord(schema, state);
    const label = actionLabel(shown, t, bulk, modelLabel);
    const view = shown.view ?? fallback;
    const builtin = builtinName(shown) !== undefined;
    // Only an icon can stand for the label, so an action without one shows its label at every width.
    const action = { ...shown, labeledFrom: builtin || shown.icon ? shown.labeledFrom : undefined };
    const { labeledFrom } = action;
    const hasIcon = builtin ? view === 'iconButton' || !!labeledFrom : !!action.icon;
    const icon = hasIcon ? (
        <ActionIcon
            action={action}
            className={builtin && view !== 'iconButton' && labeledFrom ? ICON_UNTIL[labeledFrom] : undefined}
        />
    ) : null;
    // An icon whose label hides, as an icon button's or a narrow container's, shows the label as its tooltip.
    const tooltip = state.tooltip ?? action.tooltip ?? (view === 'iconButton' || labeledFrom ? label : undefined);
    const props = triggerButton(view, action, label, { joined, inline, hint });
    // The selection bar draws the trigger under a coarse pointer's target.
    if (bulk) props.className = cn(props.className, 'relative hit-area');
    const content = <TriggerContent view={view} style={action} label={label} icon={icon} running={running} />;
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

// As long as a tooltip's delay, in milliseconds.
const REASON_DELAY = 600;

// A disabled trigger stays focusable and says why through `aria-describedby` and a popover, which a tap or Enter opens
// too, since a touch screen shows no tooltip.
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
    // The menu closes on run, so the focus returns to its trigger.
    onRun: () => void;
};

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
                <span className={cn('status-badge ms-auto', colorClass(action.badge.color ?? 'primary', 'subtle'))}>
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

// A URL that could run script links nowhere, and one in a new tab gets no access to the panel's window.
function link(url: string, action: Action, panelPath: string) {
    if (!isSafeUrl(url)) return <a />;
    if (action.shouldOpenUrlInNewTab) return <a href={url} target="_blank" rel="noopener noreferrer" />;
    // A built-in action's page is the panel's, at the path of the URL that the application's own URL builds.
    if (builtinName(action)) return <Link href={pathOf(url)} />;
    return isPanelUrl(url, panelPath) ? <Link href={url} /> : <a href={url} />;
}

export function pathOf(url: string) {
    const target = new URL(url, window.location.href);
    return target.pathname + target.search;
}

export function isPanelUrl(url: string, panelPath: string) {
    const target = new URL(url, window.location.href);
    return (
        target.origin === window.location.origin &&
        (target.pathname === panelPath || target.pathname.startsWith(`${panelPath}/`))
    );
}
