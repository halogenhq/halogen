import { localeOf, placeOf, type Auth, type Locale, type Panel, type Place } from '@halogenhq/core';
import type { Page } from '@inertiajs/core';
import { usePage } from '@inertiajs/react';
import { createContext, use, useMemo, type Context, type ReactNode } from 'react';
import { useKept } from '@/hooks/use-kept';

export const PanelContext = createContext<Panel | null>(null);
export const AuthContext = createContext<Auth | null>(null);
export const LocaleContext = createContext<Locale | null>(null);
export const PlaceContext = createContext<Place | null>(null);
export const PageUrlContext = createContext<string | null>(null);
export const LivePropsContext = createContext<LiveProps | null>(null);

type LiveProps = NonNullable<Page['liveProps']>;

const NOT_LIVE: LiveProps = {};

// What the pages of a panel share and most responses bring unchanged, each in a context of its own, so that a response
// renders none of its readers until what they read changes. The layouts provide it, and so does a page without one.
export function PanelProvider({ children }: { children: ReactNode }) {
    const page = usePage();
    const { props } = page;
    const panel = useKept(props.panel);
    const auth = useKept(props.auth);
    const locale = useLocaleOf(panel);
    const place = useKept(placeOf(page));
    const liveProps = useKept(page.liveProps ?? NOT_LIVE);
    return (
        <PanelContext value={panel}>
            <AuthContext value={auth}>
                <LocaleContext value={locale}>
                    <PlaceContext value={place}>
                        <PageUrlContext value={page.url}>
                            <LivePropsContext value={liveProps}>{children}</LivePropsContext>
                        </PageUrlContext>
                    </PlaceContext>
                </LocaleContext>
            </AuthContext>
        </PanelContext>
    );
}

export function useLocaleOf(panel: Panel): Locale {
    const locale = panel?.locale;
    const catalogUrl = panel?.catalogUrl;
    const timezone = panel?.timezone;
    const formattingLocale = panel?.formattingLocale;
    return useMemo(
        () => localeOf({ locale, catalogUrl, timezone, formattingLocale }),
        [locale, catalogUrl, timezone, formattingLocale],
    );
}

export function usePanel(): Panel {
    return useProvided(PanelContext);
}

export function useAuth(): Auth {
    return useProvided(AuthContext);
}

export function useLocale(): Locale {
    return useProvided(LocaleContext);
}

export function usePlace(): Place {
    return useProvided(PlaceContext);
}

export function usePageUrl(): string {
    return useProvided(PageUrlContext);
}

// The props that the panel's socket reloads, by name.
export function useLiveProps(): LiveProps {
    return useProvided(LivePropsContext);
}

function useProvided<T>(context: Context<T | null>): T {
    const value = use(context);
    if (value === null) throw new Error("A panel's component renders inside a PanelProvider.");
    return value;
}
