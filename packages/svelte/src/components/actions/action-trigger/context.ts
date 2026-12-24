import {
    builtinName,
    isPanelUrl,
    isSafeUrl,
    pathOf,
    type Action,
    type ActionGroup,
    type ContainerSize,
    type RecordActionState,
} from '@halogenhq/core';

// A joined group's popups render beside it: its child rules would round the last popup as its last button
// (shadcn-ui/ui#13019).
export const POPUP_CONTAINER = Symbol('halogen-popup-container');

export type PopupContainer = () => HTMLElement | undefined;

export type TriggerStyle = Pick<ActionGroup, 'color' | 'outlined' | 'size' | 'iconPosition' | 'labeledFrom' | 'badge'>;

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
export const ICON_UNTIL: Record<ContainerSize, string> = {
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

export function onRecord(action: Action, state: RecordActionState | undefined): Action {
    if (!state) return action;
    return {
        ...action,
        label: state.label ?? action.label,
        icon: state.icon ?? action.icon,
        color: state.color ?? action.color,
        badge: state.badge ?? action.badge,
    };
}

// How an action links to its URL: through Inertia to a page of the panel, or else as a plain link.
export type LinkTarget = { isPage: boolean; attributes: { href?: string; target?: '_blank'; rel?: string } };

// A link in a new tab gets no access to the panel's window.
export function linkOf(url: string, action: Action, panelPath: string): LinkTarget {
    // A URL that could run script links nowhere.
    if (!isSafeUrl(url)) return { isPage: false, attributes: {} };
    if (action.openUrlInNewTab) {
        return { isPage: false, attributes: { href: url, target: '_blank', rel: 'noopener noreferrer' } };
    }
    // A built-in action's page is the panel's, at the path of the URL that the application's own URL builds.
    if (builtinName(action)) return { isPage: true, attributes: { href: pathOf(url) } };
    return { isPage: isPanelUrl(url, panelPath), attributes: { href: url } };
}
