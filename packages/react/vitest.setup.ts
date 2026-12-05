import { vi } from 'vitest';
import translations from '../../crates/halogen/resources/lang/en.json';

// Components look their messages up in the page's shared catalog, which the tests render without a page. A test may
// give the page other props with `vi.mocked(usePage).mockReturnValue(..)`.
vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<typeof import('@inertiajs/react')>()),
    usePage: vi.fn(() => ({ props: { panel: { locale: 'en' }, auth: { user: null }, translations } })),
}));

// jsdom has no top layer, animations, scrolling or media queries. UI SDK's testing guide gives these stubs to a DOM
// test that only needs a popup to render; a desktop's width keeps the dialogs dialogs. A test may stub `matchMedia`.
if (typeof window !== 'undefined') {
    HTMLElement.prototype.showPopover ??= function () {};
    HTMLElement.prototype.hidePopover ??= function () {};
    Element.prototype.getAnimations ??= () => [];
    Element.prototype.scrollIntoView ??= () => {};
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
}
