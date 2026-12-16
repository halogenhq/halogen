// @vitest-environment jsdom
import { cleanup, render, screen } from '@testing-library/react';
import { memo } from 'react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { useTimeZone } from '@/lib/format';
import { useDirection, useTranslator } from '@/lib/i18n';
import { PanelProvider, useAuth, usePanel } from '@/lib/panel-context';
import { catalogOf, english } from '@/test/catalog';
import { PageContext, reload, visit, type SharedPage } from '@/test/page';

vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<typeof import('@inertiajs/react')>()),
    usePage: (await import('@/test/page')).usePage,
}));
vi.unmock('@/lib/panel-context');

const renders = { brand: 0, user: 0, words: 0 };

const Brand = memo(function Brand() {
    renders.brand++;
    const panel = usePanel();
    return <p>{`${panel.brandName} ${panel.tenant?.name ?? ''}`}</p>;
});

const User = memo(function User() {
    renders.user++;
    return <p>{useAuth().user?.name}</p>;
});

const Words = memo(function Words() {
    renders.words++;
    const t = useTranslator();
    return <p dir={useDirection()}>{`${t('pages.dashboard.title')} ${useTimeZone()}`}</p>;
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
        </PanelProvider>
    </PageContext>
);

beforeEach(() => {
    Object.assign(renders, { brand: 0, user: 0, words: 0 });
});

afterEach(cleanup);

describe('what every page of a panel shares', () => {
    it('renders none of its readers on a response that brings it unchanged', () => {
        const { rerender } = render(on(page));
        expect(renders).toEqual({ brand: 1, user: 1, words: 1 });
        rerender(on(reload(page, { navigationBadges: { '/admin/posts': { label: '3' } } })));
        rerender(on(visit(page)));
        expect(renders).toEqual({ brand: 1, user: 1, words: 1 });
    });

    it("renders the panel's readers alone when a visit brings another tenant", () => {
        const { rerender } = render(on(page));
        const tenant = { name: 'Anvil' };
        rerender(on(visit(page, { panel: { ...page.props.panel, path: '/admin/anvil', tenant } })));
        expect(screen.getByText('The Forge Anvil')).toBeTruthy();
        expect(renders).toEqual({ brand: 2, user: 1, words: 1 });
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
        expect(renders.user).toBe(1);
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
