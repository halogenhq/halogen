import { builtinName, isSafeUrl, pathOf, type Action, type ActionGroup, type ContainerSize } from '@halogenhq/core';
import { Link } from '@inertiajs/vue3';
import type { Component, InjectionKey } from 'vue';

// A joined group's popups render beside it: its child rules would round the last popup as its last button
// (shadcn-ui/ui#13019).
export const PopupContainer: InjectionKey<() => HTMLElement | null> = Symbol('halogen-popup-container');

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

// What draws the link of an action, with its attributes. A link in a new tab gets no access to the panel's window.
export function linkOf(
    url: string,
    action: Action,
    isPanelUrl: (url: string) => boolean,
): [string | Component, Record<string, string>] {
    // A URL that could run script links nowhere.
    if (!isSafeUrl(url)) return ['a', {}];
    if (action.openUrlInNewTab) return ['a', { href: url, target: '_blank', rel: 'noopener noreferrer' }];
    // A built-in action's page is the panel's, at the path of the URL that the application's own URL builds.
    if (builtinName(action)) return [Link, { href: pathOf(url) }];
    return [isPanelUrl(url) ? Link : 'a', { href: url }];
}
