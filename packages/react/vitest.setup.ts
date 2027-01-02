import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { followPage, keepIconNodes, trackVisits } from '@halogenhq/core';
import { configure } from '@testing-library/react';
import { overlays } from '@ui-sdk/core/overlays';
import { afterAll, afterEach, inject, vi } from 'vitest';

declare global {
    var __UI_SDK_STRICT__: boolean | undefined;
}

// What the app's entry starts before Inertia, which the components' writes and toasts read.
trackVisits();
followPage();

// The server sends the drawing of each icon that it names, which the components' tests render without a page.
const drawings = fileURLToPath(import.meta.resolve('lucide-static/icon-nodes.json'));
keepIconNodes({ iconNodes: JSON.parse(readFileSync(drawings, 'utf8')) });

// A component's first lazy chunk can take past Testing Library's one second to load on a busy CI runner.
configure({ asyncUtilTimeout: 10_000 });

// A chunk that the last test asked for may still load, which fails the run once the file's environment is gone.
afterAll(() => vi.dynamicImportSettled());

// UI SDK's development warnings fail the test that causes them.
globalThis.__UI_SDK_STRICT__ = true;

// The panel's app draws the toasts, which a component that is rendered alone doesn't have around it.
overlays.attachHost();

// Components look their messages up in the catalog that the page names, which the tests render without a page. A test
// may give the page other props with `vi.mocked(usePage).mockReturnValue(..)`.
vi.mock('@inertiajs/react', async (original) => {
    const { english } = await import('@/test/catalog');
    return {
        ...(await original<typeof import('@inertiajs/react')>()),
        usePage: vi.fn(() => ({
            props: { panel: { locale: 'en', formattingLocale: 'en', catalogUrl: english }, auth: { user: null } },
        })),
    };
});

// A test that renders a component alone has no `PanelProvider` above it, so its hooks read the page that the test gives.
// `vi.unmock('@/lib/panel-context')` takes the hooks as they are, for a test that counts renders.
vi.mock(import('@/lib/panel-context'), async (original) => {
    const context = await original();
    const { use } = await import('react');
    const { usePage } = await import('@inertiajs/react');
    const { placeOf } = await import('@halogenhq/core');
    return {
        ...context,
        usePanel: () => {
            const { panel } = usePage().props;
            return use(context.PanelContext) ?? panel;
        },
        useAuth: () => {
            const { auth } = usePage().props;
            return use(context.AuthContext) ?? auth;
        },
        useLocale: () => {
            const locale = context.useLocaleOf(usePage().props.panel);
            return use(context.LocaleContext) ?? locale;
        },
        usePlace: () => {
            const place = placeOf(usePage());
            return use(context.PlaceContext) ?? place;
        },
        usePageUrl: () => {
            const { url } = usePage();
            return use(context.PageUrlContext) ?? url;
        },
        useLiveProps: () => {
            const { liveProps = {} } = usePage();
            return use(context.LivePropsContext) ?? liveProps;
        },
    };
});

// jsdom has no top layer, animations, layout, scrolling or media queries. These are the stubs of UI SDK's testing guide
// (`@ui-sdk/core`'s `skills/ui-sdk/references/testing.md`) that the renderer's popups and focus need, assigned rather
// than defaulted, since jsdom has some of them without the parts that matter. A media query's list answers the
// window's width as it is when read, as `useIsBelow` keeps one list per breakpoint, so a test sets the width with
// `vi.spyOn(window, 'innerWidth', 'get')`; jsdom's 1024px keeps the dialogs dialogs.
if (typeof window !== 'undefined') {
    HTMLElement.prototype.showPopover = function () {};
    HTMLElement.prototype.hidePopover = function () {};
    Element.prototype.getAnimations = () => [];
    Element.prototype.scrollIntoView = function () {};
    Element.prototype.scrollTo = function () {};
    Element.prototype.checkVisibility = () => true;
    Element.prototype.getClientRects = () => [] as unknown as DOMRectList;
    document.elementFromPoint = () => null;
    document.elementsFromPoint = () => [];
    globalThis.ResizeObserver ??= class {
        observe() {}
        unobserve() {}
        disconnect() {}
    };
    // Nothing scrolls into view, so an observer reports nothing; a test that scrolls stubs its own.
    globalThis.IntersectionObserver ??= class {
        observe() {}
        unobserve() {}
        disconnect() {}
        takeRecords() {
            return [];
        }
    } as unknown as typeof IntersectionObserver;
    window.matchMedia = (query: string) =>
        ({
            get matches() {
                return matchesWidth(query, window.innerWidth);
            },
            media: query,
            addEventListener: () => {},
            removeEventListener: () => {},
        }) as unknown as MediaQueryList;
    document.head.append(
        Object.assign(document.createElement('style'), { textContent: '[popover] { display: block !important }' }),
    );
    // The theme's breakpoints (`vitest.config.ts`), which a component that switches with the window reads.
    document.head.append(
        Object.assign(document.createElement('style'), { textContent: `:root { ${inject('breakpoints')} }` }),
    );
    // jsdom's ranges have no geometry either, which ProseMirror measures to scroll the rich editor's selection into view.
    Range.prototype.getClientRects = () => [] as unknown as DOMRectList;
    Range.prototype.getBoundingClientRect = () => new DOMRect();
    // Nor a layout: a chart draws nothing until its container has a size.
    for (const [side, size] of [
        ['clientWidth', 640],
        ['clientHeight', 256],
    ] as const) {
        Object.defineProperty(HTMLElement.prototype, side, {
            configurable: true,
            get(this: HTMLElement) {
                return this.classList.contains('recharts-responsive-container') ? size : 0;
            },
        });
    }

    // UI SDK's live regions sit on the body, outside what Testing Library's `cleanup` unmounts, and write each message
    // 100 ms after it came, so a test would find the last test's message in them. Taken away after each test, they
    // come back empty with the next message, and a message still on its way lands in a region that is gone.
    afterEach(() => {
        for (const region of document.querySelectorAll('[data-ui-sdk-announcer]')) region.remove();
    });
}

// The theme's `(width < 40rem)` and the registry's `(max-width: 767px)`; any other query matches nothing.
function matchesWidth(query: string, width: number) {
    const below = /^\(width < ([\d.]+)(rem|px)\)$/.exec(query);
    if (below) return width < Number(below[1]) * (below[2] === 'rem' ? 16 : 1);
    const max = /^\(max-width: ([\d.]+)px\)$/.exec(query);
    return max ? width <= Number(max[1]) : false;
}
