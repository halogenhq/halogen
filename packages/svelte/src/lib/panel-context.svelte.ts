import { directionOf, placeOf, translator, type Auth, type Panel, type Place, type Translator } from '@halogenhq/core';
import { usePage } from '@inertiajs/svelte';
import { getContext } from 'svelte';
import { useKept } from '@/lib/use-kept.svelte';
import type { Current } from '@/lib/use-snapshot.svelte';

export type Locale = {
    t: Translator;
    language: string;
    timeZone: string;
    formattingLocale: string;
    direction: 'ltr' | 'rtl';
};

export type PanelContext = {
    panel: Current<Panel>;
    auth: Current<Auth>;
    locale: Current<Locale>;
    place: Current<Place>;
};

export const PANEL_CONTEXT = Symbol('halogen-panel');

// What the pages of a panel share and most responses bring unchanged. The app provides it to every component, a page
// without a layout and a host's component included, and a test provides its own.
export function panelContext(): PanelContext {
    const page = usePage();
    const panel = useKept(() => page.props.panel);
    const auth = useKept(() => page.props.auth);
    const place = useKept(() => placeOf(page));
    let last: { source: string; locale: Locale } | undefined;
    const locale = $derived.by(() => {
        const { locale: tag, catalogUrl, timezone, formattingLocale } = panel.current ?? {};
        const source = JSON.stringify([tag, catalogUrl, timezone, formattingLocale]);
        if (last?.source !== source) {
            last = { source, locale: localeOf({ locale: tag, catalogUrl, timezone, formattingLocale }) };
        }
        return last.locale;
    });
    return {
        panel,
        auth,
        locale: {
            get current() {
                return locale;
            },
        },
        place,
    };
}

// The context that the app mounts with.
export function providePanel(): Map<symbol, PanelContext> {
    return new Map([[PANEL_CONTEXT, panelContext()]]);
}

export function localeOf(
    panel: Partial<Pick<Panel, 'locale' | 'catalogUrl' | 'timezone' | 'formattingLocale'>>,
): Locale {
    const t = translator({ panel: { locale: panel.locale, catalogUrl: panel.catalogUrl } });
    return {
        t,
        language: panel.locale ?? '',
        timeZone: panel.timezone ?? '',
        formattingLocale: panel.formattingLocale ?? '',
        direction: directionOf(t),
    };
}

export function usePanel(): Current<Panel> {
    return provided().panel;
}

export function useAuth(): Current<Auth> {
    return provided().auth;
}

export function useLocale(): Current<Locale> {
    return provided().locale;
}

export function usePlace(): Current<Place> {
    return provided().place;
}

function provided(): PanelContext {
    const context = getContext<PanelContext | undefined>(PANEL_CONTEXT);
    if (!context) throw new Error("A panel's component renders in an app that provides the panel.");
    return context;
}
