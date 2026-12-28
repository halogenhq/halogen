/** @module @internal */

// `@halogenhq/core/error-page`: what the page of a failed visit says, and where it leads on.

import type { ErrorDenial, NavigationItem, PageError, SharedProps } from './contract.gen';
import { describeError, errorDescription, UNEXPLAINED_DENIAL } from './errors';
import type { Translator } from './i18n';
import { isMember } from './member';
import { matches, navigationItems } from './navigation';
import { isPanelUrl, resolveUrl } from './url';

export type FailedPage = {
    error: PageError;
    denial?: ErrorDenial;
    // What the page says in place of its status's message, as for a host's page that doesn't render.
    description?: string;
    // The server's, on the page of its own failure.
    requestId?: string;
    // A page whose code failed to load says so in place of its status, and offers to load it again.
    loadFailed?: boolean;
};

export function errorTitle(t: Translator, { error, loadFailed }: FailedPage): string {
    return loadFailed ? t('errors.load_failed') : describeError(t, error.status).title;
}

export type ErrorPart = { text: string; isCode: boolean };

export function errorParts(t: Translator, { error, denial, description, requestId }: FailedPage): ErrorPart[] {
    if (requestId !== undefined) {
        return [{ text: `${asSentence(errorDescription(t, error))} `, isCode: false }, ...requestIdParts(t, requestId)];
    }
    if (description !== undefined || !denial) {
        return [{ text: description ?? errorDescription(t, error), isCode: false }];
    }
    return denialParts(t, denial, error.message === UNEXPLAINED_DENIAL ? '' : error.message);
}

// What the policy hides, or the policy's own message, then the method to check, which is set as code. The server names
// the method in debug alone, without telling whether it refused or something asked before it.
export function denialParts(t: Translator, { label, policyMethod }: ErrorDenial, message = ''): ErrorPart[] {
    const hidden = label ? t('errors.hidden.resource', { label }) : t('errors.hidden.page');
    const said = message ? asSentence(message) : hidden;
    if (!policyMethod) return [{ text: `${said} ${t('errors.hidden.no_policy')}`, isCode: false }];
    const [before = '', after = ''] = t('errors.hidden.check', { policy: '\0' }).split('\0');
    return [
        { text: `${said} ${before}`, isCode: false },
        { text: policyMethod, isCode: true },
        { text: after, isCode: false },
    ];
}

// What a user tells whoever reads the log, which has the ID on each line of the request.
export function requestIdParts(t: Translator, id: string): ErrorPart[] {
    const [before = '', after = ''] = t('errors.request_id', { id: '\0' }).split('\0');
    return [
        { text: before, isCode: false },
        { text: id, isCode: true },
        ...(after ? [{ text: after, isCode: false }] : []),
    ];
}

const asSentence = (text: string) => text.replace(/[^.!?…]$/, '$&.');

export type WayOn = { label: string } & (
    | { to: 'panel'; url: string }
    | { to: 'login'; url: string }
    | { to: 'back' }
    | { to: 'reload' }
);

type Props = Partial<SharedProps>;

const pathname = (url: string) => resolveUrl(url).pathname.replace(/\/+$/, '');

// A cluster opens the first of its members, one segment below its own.
function mayLeadBack({ url, isCluster }: NavigationItem): boolean {
    const failed = pathname(window.location.pathname);
    const target = pathname(url);
    if (target === failed) return true;
    return !!isCluster && failed.startsWith(`${target}/`) && !failed.slice(target.length + 1).includes('/');
}

// The menu holds what the user may open. A link of the host's own may leave the panel.
function openItems(props: Props): NavigationItem[] {
    const { panel } = props;
    if (!panel || !isMember(props)) return [];
    return navigationItems(panel.navigation).filter(
        (item) => !item.openUrlInNewTab && isPanelUrl(item.url, panel.path) && !mayLeadBack(item),
    );
}

// The menu's item that the failed page sits under, such as Posts, never one that may lead to the failed page.
export function parentItem(props: Props): NavigationItem | undefined {
    const { pathname: failed, search } = window.location;
    return openItems(props)
        .filter((item) => matches(item.activePattern, failed + search))
        .reduce<NavigationItem | undefined>(
            (closest, item) => (closest && closest.activePattern.length >= item.activePattern.length ? closest : item),
            undefined,
        );
}

// Where the panel sets no home, its own path shows the dashboard, or a user outside a tenant their tenants. Nothing on the
// wire tells whether it refuses the user.
function ownHome(props: Props, t: Translator): { label: string; url: string } | undefined {
    const { auth, panel } = props;
    if (!auth?.user || !panel) return undefined;
    const isShown = isMember(props) ? panel.homeUrl === undefined : panel.tenant === null;
    const url = panel.path || '/';
    if (!isShown || pathname(url) === pathname(window.location.pathname)) return undefined;
    return {
        label: panel.homeUrl === undefined ? (panel.homeLabel ?? t('pages.dashboard.title')) : panel.brandName,
        url,
    };
}

const PASSES = [423, 429];

// The first is the page's main button. A page opened in a new tab has no way back.
export function waysOn(props: Props, t: Translator, { error: { status }, loadFailed }: FailedPage): WayOn[] {
    const back: WayOn[] = window.history.length > 1 ? [{ to: 'back', label: t('errors.actions.back') }] : [];
    if (loadFailed) return [{ to: 'reload', label: t('errors.actions.reload') }, ...back];
    const loginUrl = props.auth?.user ? null : props.panel?.loginUrl;
    const items = openItems(props);
    const { homeUrl } = props.panel ?? {};
    const home = homeUrl && items.find((item) => pathname(item.url) === pathname(homeUrl));
    // The failed page's list, or else the home, or else the first page of the menu.
    const own = ownHome(props, t);
    const page = parentItem(props) || home || own || items[0];
    const main: WayOn[] = page
        ? [{ to: 'panel', url: page.url, label: t('errors.actions.go_to', { label: page.label }) }]
        : loginUrl && pathname(loginUrl) !== pathname(window.location.pathname)
          ? [{ to: 'login', url: loginUrl, label: t('errors.actions.login') }]
          : [];
    if (status >= 500 || PASSES.includes(status)) {
        return [...main, { to: 'reload', label: t('errors.actions.retry') }];
    }
    // The page before a refusal is where the user found the link that refuses them. It stays beside a page that may refuse
    // them too.
    return status === 403 && page && page !== own ? main : [...main, ...back];
}
