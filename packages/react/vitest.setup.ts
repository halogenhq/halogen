import { vi } from 'vitest';
import translations from '../../crates/halogen/resources/lang/en.json';

declare global {
    var __UI_SDK_STRICT__: boolean | undefined;
}

// UI SDK's development warnings fail the test that causes them.
globalThis.__UI_SDK_STRICT__ = true;

// Components look their messages up in the page's shared catalog, which the tests render without a page. A test may
// give the page other props with `vi.mocked(usePage).mockReturnValue(..)`.
vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<typeof import('@inertiajs/react')>()),
    usePage: vi.fn(() => ({ props: { panel: { locale: 'en' }, auth: { user: null }, translations } })),
}));

// jsdom has no top layer, animations, layout, scrolling or media queries. These are the stubs of UI SDK's testing guide
// (`@ui-sdk/core`'s `skills/ui-sdk/references/testing.md`) that the renderer's popups and focus need, assigned rather
// than defaulted, since jsdom has some of them without the parts that matter; a desktop's width keeps the dialogs
// dialogs. A test may stub `matchMedia`.
if (typeof window !== 'undefined') {
    HTMLElement.prototype.showPopover = function () {};
    HTMLElement.prototype.hidePopover = function () {};
    Element.prototype.getAnimations = () => [];
    Element.prototype.scrollIntoView = function () {};
    Element.prototype.checkVisibility = () => true;
    Element.prototype.getClientRects = () => [] as unknown as DOMRectList;
    globalThis.ResizeObserver ??= class {
        observe() {}
        unobserve() {}
        disconnect() {}
    };
    window.matchMedia ??= (query: string) =>
        ({
            matches: false,
            media: query,
            addEventListener: () => {},
            removeEventListener: () => {},
        }) as unknown as MediaQueryList;
    document.head.append(
        Object.assign(document.createElement('style'), { textContent: '[popover] { display: block !important }' }),
    );
    // jsdom's ranges have no geometry either, which ProseMirror measures to scroll the rich editor's selection into view.
    Range.prototype.getClientRects = () => [] as unknown as DOMRectList;
    Range.prototype.getBoundingClientRect = () => new DOMRect();
}
