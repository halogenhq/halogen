// @vitest-environment jsdom
import { render as mount, screen } from '@testing-library/svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { tick } from 'svelte';
import { catalogOf } from '@/test/catalog';
import { page } from '@/test/page.svelte';
import { render } from '@/test/render';
import Shared from '@/test/shared.svelte';

const rendered = vi.fn<(part: 'brand' | 'user' | 'words') => void>();

function renders() {
    const parts = rendered.mock.calls.flat();
    const of = (part: string) => parts.filter((each) => each === part).length;
    return { brand: of('brand'), user: of('user'), words: of('words') };
}

const first = JSON.stringify(page.props);

// A response's props, equal to the last ones but never the same objects.
async function visit(props: object = {}) {
    page.props = { ...JSON.parse(first), ...props };
    await tick();
}

afterEach(async () => {
    rendered.mockClear();
    await visit();
});

describe('what every page of a panel shares', () => {
    it('renders none of its readers on a response that brings it unchanged', async () => {
        render(Shared, { read: rendered });
        expect(renders()).toEqual({ brand: 1, user: 1, words: 1 });
        await visit({ navigationBadges: { '/admin/posts': { label: '3' } } });
        expect(renders()).toEqual({ brand: 1, user: 1, words: 1 });
    });

    it("renders the panel's readers alone when a visit brings another tenant", async () => {
        render(Shared, { read: rendered });
        await visit({ panel: { ...JSON.parse(first).panel, path: '/admin/anvil', tenant: { name: 'Anvil' } } });
        expect(screen.getByText('The Forge Anvil')).toBeTruthy();
        expect(renders()).toEqual({ brand: 2, user: 1, words: 1 });
    });

    it('gives the words, the direction and the time zone of the locale that a visit brings', async () => {
        render(Shared, { read: rendered });
        const catalogUrl = catalogOf({ 'pages.dashboard.title': 'لوحة التحكم', 'layout.direction': 'rtl' });
        await visit({ panel: { ...JSON.parse(first).panel, locale: 'ar', catalogUrl, timezone: 'Asia/Riyadh' } });
        expect(screen.getByText('لوحة التحكم Asia/Riyadh').getAttribute('dir')).toBe('rtl');
        expect(renders().user).toBe(1);
    });

    it('says what a component outside a panel misses', () => {
        expect(() => mount(Shared, { read: rendered })).toThrow('panel');
    });
});
