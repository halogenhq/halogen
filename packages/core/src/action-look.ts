import { actionLabel } from './action-words';
import { builtinName, hasOwnIcon } from './builtin-actions';
import type {
    Action,
    ActionItem,
    ActionSize,
    ActionView,
    Color,
    ContainerSize,
    DropdownPlacement,
    RecordActionState,
} from './contract.gen';
import type { Translator } from './i18n';
import { onRecord } from './record-run';

export const LABELED_FROM: Record<ContainerSize, string> = {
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

// A small modal is centred, and any other keeps its header at the start and its buttons at the end.
export function alignmentOf(action: Action) {
    return action.modalWidth === 'sm'
        ? { header: 'items-center text-center', footer: 'justify-center' }
        : { header: '', footer: 'justify-end' };
}

// How an action's trigger shows, whichever tag it is.
export type TriggerLook = {
    action: Action;
    view: ActionView;
    label: string;
    button: {
        view: ActionView;
        size?: ActionSize;
        color?: Color;
        outlined?: boolean;
        joined?: boolean;
        inline?: boolean;
        hint?: boolean;
        'aria-label'?: string;
        class?: string;
    };
    hasIcon: boolean;
    iconClass?: string;
    tooltip?: string;
    // Why it is disabled.
    reason?: string;
};

export function triggerLook(
    {
        action: schema,
        state,
        view: fallback,
        bulk,
        joined,
        modelLabel,
        inline,
        hint,
    }: {
        action: Action;
        state: RecordActionState;
        view: ActionView;
        bulk?: boolean;
        joined?: boolean;
        modelLabel?: string;
        inline?: boolean;
        hint?: boolean;
    },
    t: Translator,
): TriggerLook {
    const shown = onRecord(schema, state);
    const label = actionLabel(shown, t, bulk, modelLabel);
    const view = shown.view ?? fallback;
    const builtin = builtinName(shown) !== undefined && !hasOwnIcon(shown);
    // Only an icon can stand for the label, so an action without one shows its label at every width.
    const action = { ...shown, labeledFrom: builtin || shown.icon ? shown.labeledFrom : undefined };
    const { labeledFrom } = action;
    return {
        action,
        view,
        label,
        button: {
            view,
            size: action.size,
            color: action.color,
            outlined: action.outlined,
            joined,
            inline,
            hint,
            'aria-label': view === 'iconButton' || labeledFrom ? label : undefined,
            // The selection bar draws the trigger under a coarse pointer's target.
            class: bulk ? 'relative hit-area' : undefined,
        },
        hasIcon: builtin ? view === 'iconButton' || !!labeledFrom : !!action.icon,
        iconClass: builtin && view !== 'iconButton' && labeledFrom ? ICON_UNTIL[labeledFrom] : undefined,
        // An icon whose label hides, as an icon button's or a narrow container's, shows the label as its tooltip.
        tooltip: state.tooltip ?? action.tooltip ?? (view === 'iconButton' || labeledFrom ? label : undefined),
        reason: state.disabled ? (state.tooltip ?? action.tooltip) : undefined,
    };
}

// A row's one button has no frame or color, so that a page of them stays quieter than its titles. The action's color
// fills the button that confirms it.
export function quietItem(item: ActionItem): ActionItem {
    return 'group' in item || item.view ? item : { ...item, view: 'link', size: item.size ?? 'md', color: undefined };
}

export function menuPlacement(placement: DropdownPlacement | null | undefined) {
    const [side, align = 'center'] = (placement ?? 'bottom-end').split('-') as [
        'top' | 'bottom' | 'left' | 'right',
        'start' | 'end' | 'center' | undefined,
    ];
    return { side, align };
}
