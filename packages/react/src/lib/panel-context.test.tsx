// @vitest-environment jsdom
import { cleanup, render, screen } from '@testing-library/react';
import { memo } from 'react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { useTimeZone } from '@/lib/format';
import { useDirection, useTranslator } from '@/lib/i18n';
import { useIsLive } from '@/hooks/use-polling';
import { PanelProvider, useAuth, usePanel } from '@/lib/panel-context';
import { catalogOf, english } from '@/test/catalog';
import { PageContext, reload, visit, type SharedPage } from '@/test/page';

vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<typeof import('@inertiajs/react')>()),
    usePage: (await import('@/test/page')).usePage,
}));
vi.unmock('@/lib/panel-context');

const rendered = vi.fn<(part: 'brand' | 'user' | 'words' | 'live') => void>();

const Brand = memo(function Brand() {
    rendered('brand');
    const panel = usePanel();
    return <p>{`${panel.brandName} ${panel.tenant?.name ?? ''}`}</p>;
});

const User = memo(function User() {
    rendered('user');
    return <p>{useAuth().user?.name}</p>;
});

const Words = memo(function Words() {
    rendered('words');
    const t = useTranslator();
    return <p dir={useDirection()}>{`${t('pages.dashboard.title')} ${useTimeZone()}`}</p>;
});

const Live = memo(function Live() {
    rendered('live');
    return <p>{useIsLive(['records']) ? 'Live' : 'Polls'}</p>;
});

const page = {
    component: 'Halogen/Dashboard',
    url: '/admin',
    version: null,
    props: {
        panel: {
            path: '/admin',
            brandName: 'The Forge',
            locale: 'en',
            catalogUrl: english,
            formattingLocale: 'en',
            timezone: 'UTC',
            navigation: [{ label: 'Newsroom', items: [] }],
        },
        auth: { user: { id: 1, name: 'Linh' } },
    },
} as unknown as SharedPage;

const on = (page: SharedPage) => (
    <PageContext value={page}>
        <PanelProvider>
            <Brand />
            <User />
            <Words />
            <Live />
        </PanelProvider>
    </PageContext>
);

function renders() {
    const parts = rendered.mock.calls.flat();
    const of = (part: string) => parts.filter((each) => each === part).length;
    return { brand: of('brand'), user: of('user'), words: of('words') };
}

beforeEach(() => {
    rendered.mockClear();
});

afterEach(cleanup);

describe('what every page of a panel shares', () => {
    it('renders none of its readers on a response that brings it unchanged', () => {
        const { rerender } = render(on(page));
        expect(renders()).toEqual({ brand: 1, user: 1, words: 1 });
        rerender(on(reload(page, { navigationBadges: { '/admin/posts': { label: '3' } } })));
        rerender(on(visit(page)));
        expect(renders()).toEqual({ brand: 1, user: 1, words: 1 });
    });

    it("renders the panel's readers alone when a visit brings another tenant", () => {
        const { rerender } = render(on(page));
        const tenant = { name: 'Anvil' };
        rerender(on(visit(page, { panel: { ...page.props.panel, path: '/admin/anvil', tenant } })));
        expect(screen.getByText('The Forge Anvil')).toBeTruthy();
        expect(renders()).toEqual({ brand: 2, user: 1, words: 1 });
    });

    it('gives the words, the direction and the time zone of the locale that a visit brings', () => {
        const { rerender } = render(on(page));
        rerender(
            on(
                visit(page, {
                    panel: {
                        ...page.props.panel,
                        locale: 'ar',
                        catalogUrl: catalogOf({ 'pages.dashboard.title': 'لوحة التحكم', 'layout.direction': 'rtl' }),
                        timezone: 'Asia/Riyadh',
                    },
                }),
            ),
        );
        expect(screen.getByText('لوحة التحكم Asia/Riyadh').getAttribute('dir')).toBe('rtl');
        expect(renders().user).toBe(1);
    });

    it('renders what polls only as the socket takes its props on', () => {
        const live = () => ({ records: { listeners: [{ channel: { name: 'halogen.admin.posts' } }] } });
        const withLive = (liveProps?: unknown) => on({ ...visit(page), liveProps } as SharedPage);
        const { rerender } = render(withLive());
        expect(screen.getByText('Polls')).toBeTruthy();
        rerender(withLive(live()));
        expect(screen.getByText('Live')).toBeTruthy();
        rerender(withLive(live()));
        expect(rendered.mock.calls.flat().filter((part) => part === 'live')).toHaveLength(2);
    });

    it('says what a component outside a provider misses', () => {
        vi.spyOn(console, 'error').mockImplementation(() => {});
        expect(() =>
            render(
                <PageContext value={page}>
                    <Brand />
                </PageContext>,
            ),
        ).toThrow('PanelProvider');
        vi.restoreAllMocks();
    });
});
