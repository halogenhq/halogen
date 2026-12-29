import { builtinName, isPanelUrl, isSafeUrl, pathOf, type Action, type ActionGroup } from '@halogenhq/core';

// A joined group's popups render beside it: its child rules would round the last popup as its last button
// (shadcn-ui/ui#13019).
export const POPUP_CONTAINER = Symbol('halogen-popup-container');

export type PopupContainer = () => HTMLElement | undefined;

export type TriggerStyle = Pick<ActionGroup, 'color' | 'outlined' | 'size' | 'iconPosition' | 'labeledFrom' | 'badge'>;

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
