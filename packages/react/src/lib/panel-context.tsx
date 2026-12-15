import { directionOf, translator, type Auth, type Panel, type Translator } from '@halogenhq/core';
import type { Page } from '@inertiajs/core';
import { usePage } from '@inertiajs/react';
import { createContext, use, useMemo, type Context, type ReactNode } from 'react';
import { useKept } from '@/hooks/use-kept';

type Locale = { t: Translator; timeZone: string; formattingLocale: string; direction: 'ltr' | 'rtl' };
// The page's component and the slug of its resource, if any, which a render hook's component names its pages by.
export type Place = { component: string; resource: string | undefined };

export const PanelContext = createContext<Panel | null>(null);
export const AuthContext = createContext<Auth | null>(null);
export const LocaleContext = createContext<Locale | null>(null);
export const PlaceContext = createContext<Place | null>(null);

// What the pages of a panel share and most responses bring unchanged, each in a context of its own, so that a response
// renders none of its readers until what they read changes. The layouts provide it, and so does a page without one.
export function PanelProvider({ children }: { children: ReactNode }) {
    const page = usePage();
    const { props } = page;
    const panel = useKept(props.panel);
    const auth = useKept(props.auth);
    const locale = useLocaleOf(panel);
    const place = useKept(placeOf(page));
    return (
        <PanelContext value={panel}>
            <AuthContext value={auth}>
                <LocaleContext value={locale}>
                    <PlaceContext value={place}>{children}</PlaceContext>
                </LocaleContext>
            </AuthContext>
        </PanelContext>
    );
}

export function placeOf({ component, props }: Page): Place {
    const { resource } = props as { resource?: { slug?: string } };
    return { component, resource: resource?.slug };
}

export function useLocaleOf(panel: Panel): Locale {
    const locale = panel?.locale;
    const catalogUrl = panel?.catalogUrl;
    const timeZone = panel?.timezone;
    const formattingLocale = panel?.formattingLocale;
    return useMemo(() => {
        const t = translator({ panel: { locale, catalogUrl } });
        return { t, timeZone, formattingLocale, direction: directionOf(t) };
    }, [locale, timeZone, formattingLocale, catalogUrl]);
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

function useProvided<T>(context: Context<T | null>): T {
    const value = use(context);
    if (value === null) throw new Error("A panel's component renders inside a PanelProvider.");
    return value;
}
