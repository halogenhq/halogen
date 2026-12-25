// @vitest-environment jsdom
import { screen } from '@testing-library/vue';
import { expect, it, vi } from 'vitest';
import { defineComponent, Fragment, h, nextTick } from 'vue';
import { DockedActions, PageActionsSlot, usePageDock } from '@/components/patterns/page-header';
import AppLayout from '@/layouts/app-layout.vue';
import { english } from '@/test/catalog';
import { render, showPage } from '@/test/draw';
import { page } from '@/test/page';

vi.mock('@inertiajs/vue3', async (original) => ({
    ...(await original<typeof import('@inertiajs/vue3')>()),
    usePage: () => page,
    Head: () => null,
}));

// Each listener of a media query runs on its own, and Vue draws what it changed before the next one.
const listeners = new Set<() => void>();
const matchMedia = window.matchMedia;
window.matchMedia = (query) => {
    const media = matchMedia(query);
    media.addEventListener = (_: string, listener: unknown) => void listeners.add(listener as () => void);
    media.removeEventListener = (_: string, listener: unknown) => void listeners.delete(listener as () => void);
    return media;
};
async function turn(width: number) {
    vi.spyOn(window, 'innerWidth', 'get').mockReturnValue(width);
    // Those that the turn itself adds have read the width.
    const present = [...listeners];
    for (const listener of present) {
        listener();
        await nextTick();
        await nextTick();
    }
}

// The heading has scrolled under the top bar.
vi.stubGlobal(
    'IntersectionObserver',
    class {
        constructor(private readonly report: (entries: object[]) => void) {}
        observe() {
            this.report([{ isIntersecting: false, boundingClientRect: { height: 28, top: -400 } }]);
        }
        disconnect() {}
    },
);

const Replicate = defineComponent({
    setup() {
        const place = usePageDock(false);
        return () => h(DockedActions, { place: place.value }, () => h('button', null, 'Replicate'));
    },
});

it("settles a phone's actions in the form's bar as it turns, and takes them back whole", async () => {
    vi.spyOn(window, 'innerWidth', 'get').mockReturnValue(844);
    showPage('/admin/posts/1/edit', {
        panel: {
            path: '/admin',
            locale: 'en',
            catalogUrl: english,
            timezone: 'UTC',
            brandName: 'The Forge',
            loginField: 'email',
            navigation: [],
            sidebar: {},
        },
        auth: { user: null },
    });
    const actions = h(Fragment, [h(Replicate), h('i', { 'data-extra': '' })]);
    await render(() =>
        h(AppLayout, { title: 'Edit', actions }, () => h('form', { 'data-form': '' }, h(PageActionsSlot))),
    );
    for (const width of [390, 844, 390, 844]) {
        await turn(width);
        const place = width === 390 ? '[data-form]' : '[data-halogen-page-header]';
        expect(screen.getByRole('button', { name: 'Replicate' }).closest(place), `at ${width}px`).toBeTruthy();
        expect(document.querySelectorAll('[data-extra]')).toHaveLength(1);
        expect(document.querySelector('[data-page-actions-bar]')).toBeNull();
    }
});
