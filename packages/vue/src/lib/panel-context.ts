import { directionOf, placeOf, translator, type Auth, type Panel, type Place, type Translator } from '@halogenhq/core';
import { usePage } from '@inertiajs/vue3';
import { computed, inject, type App, type ComputedRef, type InjectionKey } from 'vue';
import { useKept } from '@/lib/use-kept';

export type Locale = {
    t: Translator;
    language: string;
    timeZone: string;
    formattingLocale: string;
    direction: 'ltr' | 'rtl';
};

export type PanelContext = {
    panel: ComputedRef<Panel>;
    auth: ComputedRef<Auth>;
    locale: ComputedRef<Locale>;
    place: ComputedRef<Place>;
};

export const PANEL_CONTEXT: InjectionKey<PanelContext> = Symbol('halogen-panel');

// What the pages of a panel share and most responses bring unchanged. The app provides it to every component, a page
// without a layout and a host's component included, and a test provides its own.
export function panelContext(): PanelContext {
    const page = usePage();
    const panel = useKept(() => page.props.panel);
    const auth = useKept(() => page.props.auth);
    const place = useKept(() => placeOf(page));
    let source: string | undefined;
    const locale = computed((previous?: Locale) => {
        const { locale: tag, catalogUrl, timezone, formattingLocale } = panel.value ?? {};
        const next = JSON.stringify([tag, catalogUrl, timezone, formattingLocale]);
        if (previous && next === source) return previous;
        source = next;
        return localeOf({ locale: tag, catalogUrl, timezone, formattingLocale });
    });
    return { panel, auth, locale, place };
}

export function providePanel(app: App): void {
    app.provide(PANEL_CONTEXT, panelContext());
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

export function usePanel(): ComputedRef<Panel> {
    return provided().panel;
}

export function useAuth(): ComputedRef<Auth> {
    return provided().auth;
}

export function useLocale(): ComputedRef<Locale> {
    return provided().locale;
}

export function usePlace(): ComputedRef<Place> {
    return provided().place;
}

function provided(): PanelContext {
    const context = inject(PANEL_CONTEXT, null);
    if (context === null) throw new Error("A panel's component renders in an app that provides the panel.");
    return context;
}
