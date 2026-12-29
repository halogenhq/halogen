import { builtinName, isSafeUrl, pathOf, type Action, type ActionGroup } from '@halogenhq/core';
import { Link } from '@inertiajs/vue3';
import type { Component, InjectionKey } from 'vue';

// A joined group's popups render beside it: its child rules would round the last popup as its last button
// (shadcn-ui/ui#13019).
export const PopupContainer: InjectionKey<() => HTMLElement | null> = Symbol('halogen-popup-container');

export type TriggerStyle = Pick<ActionGroup, 'color' | 'outlined' | 'size' | 'iconPosition' | 'labeledFrom' | 'badge'>;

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
