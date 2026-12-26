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
    // A page whose code failed to load says so in place of its status, and offers to load it again.
    loadFailed?: boolean;
};

export function errorTitle(t: Translator, { error, loadFailed }: FailedPage): string {
    return loadFailed ? t('errors.load_failed') : describeError(t, error.status).title;
}

export type ErrorPart = { text: string; isCode: boolean };

export function errorParts(t: Translator, { error, denial, description }: FailedPage): ErrorPart[] {
    if (description !== undefined || !denial) {
        return [{ text: description ?? errorDescription(t, error), isCode: false }];
    }
    return denialParts(t, denial, error.message === UNEXPLAINED_DENIAL ? '' : error.message);
}

// What the policy hides, or the policy's own message, and the method that refused, which is set as code. The server
// names the method in debug alone.
export function denialParts(t: Translator, { label, policyMethod }: ErrorDenial, message = ''): ErrorPart[] {
    const hidden = label ? t('errors.hidden.resource', { label }) : t('errors.hidden.page');
    const said = message ? message.replace(/[^.!?…]$/, '$&.') : hidden;
    if (!policyMethod) return [{ text: `${said} ${t('errors.hidden.no_policy')}`, isCode: false }];
    const [before = '', after = ''] = t('errors.hidden.by_policy', { policy: '\0' }).split('\0');
    return [
        { text: `${said} ${before}`, isCode: false },
        { text: policyMethod, isCode: true },
        { text: after, isCode: false },
    ];
}

export type WayOn = { label: string } & (
    | { to: 'panel'; url: string }
    | { to: 'login'; url: string }
    | { to: 'back' }
    | { to: 'reload' }
);

type Props = Partial<SharedProps>;

const pathname = (url: string) => resolveUrl(url).pathname.replace(/\/+$/, '');

// The menu's item that the failed page sits under, such as Posts, never the failed page itself.
export function parentItem({ panel }: Props): NavigationItem | undefined {
    const { pathname: failed, search } = window.location;
    return navigationItems(panel?.navigation ?? [])
        .filter((item) => pathname(item.url) !== pathname(failed) && matches(item.activePattern, failed + search))
        .reduce<NavigationItem | undefined>(
            (closest, item) => (closest && closest.activePattern.length >= item.activePattern.length ? closest : item),
            undefined,
        );
}

// The page's list, or else the panel's home, or else the first page of the menu, whichever isn't the page that failed.
function panelPage(props: Props, t: Translator): { label: string; url: string } | undefined {
    const { panel } = props;
    if (!panel || !props.auth?.user) return undefined;
    const items = isMember(props) ? navigationItems(panel.navigation) : [];
    const list = isMember(props) ? parentItem(props) : undefined;
    const home = panel.homeUrl ?? (panel.path || '/');
    const homeLabel =
        panel.homeUrl === undefined
            ? t('pages.dashboard.title')
            : (items.find((item) => item.url === panel.homeUrl)?.label ?? panel.brandName);
    const failed = pathname(window.location.pathname);
    return [
        ...(list ? [list] : []),
        { label: homeLabel, url: home },
        ...items.filter((item) => !item.openUrlInNewTab && isPanelUrl(item.url, panel.path)),
    ].find((page) => pathname(page.url) !== failed);
}

const PASSES = [423, 429];

// The first is the page's main button. A page opened in a new tab has no way back.
export function waysOn(props: Props, t: Translator, { error: { status }, loadFailed }: FailedPage): WayOn[] {
    const back: WayOn[] = window.history.length > 1 ? [{ to: 'back', label: t('errors.actions.back') }] : [];
    if (loadFailed) return [{ to: 'reload', label: t('errors.actions.reload') }, ...back];
    const loginUrl = props.auth?.user ? null : props.panel?.loginUrl;
    const page = panelPage(props, t);
    const main: WayOn[] = page
        ? [{ to: 'panel', url: page.url, label: t('errors.actions.go_to', { label: page.label }) }]
        : loginUrl && pathname(loginUrl) !== pathname(window.location.pathname)
          ? [{ to: 'login', url: loginUrl, label: t('errors.actions.login') }]
          : [];
    if (status >= 500 || PASSES.includes(status)) {
        return [...main, { to: 'reload', label: t('errors.actions.retry') }];
    }
    // The page before a refusal is where the user found the link that refuses them.
    return page && status === 403 ? main : [...main, ...back];
}
