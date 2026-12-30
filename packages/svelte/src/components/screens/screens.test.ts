// @vitest-environment jsdom
import type { McpScreen, ScreenPartData, TableWidgetData } from '@halogenhq/core';
import { http, router } from '@inertiajs/svelte';
import { fireEvent, screen } from '@testing-library/svelte';
import { cleanup, render, showPage } from '@/test/draw.svelte';
import { part } from '@/test/parts';
import axe from 'axe-core';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import McpScreenCard from '@/components/screens/mcp-screen.svelte';
import ScreenOutput from '@/components/screens/screen-output.svelte';
import { page } from '@/test/page.svelte';

const assistant = {
    conversationsUrl: '/admin/assistant/conversations',
    screensUrl: '/admin/screens',
    canShareScreens: true,
};

function onPage(component: string, props: Record<string, unknown>, url: string) {
    showPage(url, {
        auth: { user: { id: 1 } },
        ...props,
        panel: { path: '/admin', assistant, ...(props.panel as object) },
    });
    page.component = component;
}

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
});

it('keeps its title alone in the conversation once the page shows what it saved', async () => {
    const view = { title: 'Review desk', url: '/admin/screens/s1', parts: [] };
    onPage('Halogen/Dashboard', {}, '/admin');
    vi.spyOn(router, 'post').mockImplementation(
        (_url, _data, options) => void options?.onSuccess?.({ url: '/admin/screens/s2' } as never),
    );
    const { rerender } = await render(() => part(ScreenOutput, { view, conversation: 'c1', toolCall: 't2' }));
    await fireEvent.click(screen.getByRole('button', { name: 'Save' }));
    onPage('Halogen/Screens/Show', { saved: { id: 's2', isOwn: true }, view }, '/admin/screens/s2');
    await rerender(() => part(ScreenOutput, { view, conversation: 'c1', toolCall: 't2' }));
    expect(screen.queryByRole('link', { name: 'Open as a page' })).toBeNull();
    expect(screen.getByRole('heading', { name: 'Review desk' })).toBeTruthy();
});

describe('a card in an AI client', () => {
    const table = {
        resource: {
            slug: 'posts',
            modelLabel: 'post',
            pluralModelLabel: 'posts',
            navigationLabel: 'Posts',
            recordRouteKeyName: 'id',
            recordTitleAttribute: 'title',
            form: { columns: {}, components: [] },
            table: {
                columns: [{ component: 'TextColumn', name: 'title', label: 'Title' }],
                filters: [],
                recordActions: [],
                toolbarActions: [],
                headerActions: [],
            },
        },
        records: {
            data: ['Rust in production', 'Lifetimes in practice'].map((title, id) => ({ id, title })),
            current_page: 1,
            from: 1,
            to: 2,
            per_page: 2,
            last_page: 2,
            total: 3,
            links: [],
        },
        can: {},
        recordActions: {},
        paginated: false,
        query: { search: '', searchColumns: {}, sort: [], filters: {}, page: 1, perPage: 2 },
    } as unknown as TableWidgetData;
    const answers: Record<string, ScreenPartData> = {
        '0': { type: 'table', table },
        '1': { type: 'stats', stats: { stats: [{ label: 'Waiting', value: 3 }] } },
    };
    beforeEach(() => {
        const request = async ({ url }: { url: string }) => ({ data: JSON.stringify(answers[url]) });
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
    });
    const answer: McpScreen = {
        v: 'a1',
        readAt: '2026-12-17T08:00:00Z',
        panel: {
            brandName: 'Forge',
            url: '/admin',
            locale: 'en',
            formattingLocale: 'en',
            timezone: 'UTC',
        },
        screen: {
            title: 'To review',
            url: 'https://forge.test/admin/posts?tab=needs_review',
            parts: [{ type: 'table', dataUrl: '0' }],
        },
        data: { '0': { type: 'table', table } },
    };

    it('shows the records, how many there are, when they were read and one way to the panel', async () => {
        const { container } = await render(() => part(McpScreenCard, { answer, isStale: false }));
        expect(await screen.findByText('Rust in production')).toBeTruthy();
        expect(
            screen
                .getByRole('heading', { name: 'To review' })
                .closest('[data-slot="card-header"]')!
                .textContent!.replace(/\s/g, ''),
        ).toBe('Toreview1to2of3');
        expect(screen.getByText(/^As of Dec 17, 2026/)).toBeTruthy();
        expect(screen.queryAllByRole('button')).toEqual([]);
        expect(screen.getByRole('link', { name: 'Open in the panel' }).getAttribute('href')).toBe(answer.screen.url);
        expect((await axe.run(container, { rules: { region: { enabled: false } } })).violations).toEqual([]);
    });

    it("says a table's range beside its heading, once", async () => {
        const parts = [{ type: 'table' as const, heading: 'No reviewer', dataUrl: '0' }];
        const stats = { type: 'stats' as const, dataUrl: '1' };
        const several: McpScreen = {
            ...answer,
            screen: { ...answer.screen, parts: [...parts, stats] },
            data: { ...answer.data, '1': { type: 'stats', stats: { stats: [] } } },
        };
        for (const shown of [several, { ...answer, screen: { ...answer.screen, parts } }]) {
            const { unmount } = await render(() => part(McpScreenCard, { answer: shown, isStale: false }));
            const heading = await screen.findByRole('heading', { name: 'No reviewer' });
            expect(heading.parentElement!.parentElement!.textContent!.replace(/\s/g, '')).toBe('Noreviewer1to2of3');
            expect(screen.getAllByText('1 to 2 of 3')).toHaveLength(1);
            unmount();
        }
    });

    it('of another build shows the way to the panel alone', async () => {
        await render(() => part(McpScreenCard, { answer, isStale: true }));
        expect(screen.queryByText('Rust in production')).toBeNull();
        expect(screen.getByText('Open in the panel')).toBeTruthy();
    });
});
