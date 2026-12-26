// @vitest-environment jsdom
import type { RelationManagerTab, Resource, ResourceRecord } from '@halogenhq/core';
import { router } from '@inertiajs/svelte';
import { fireEvent, screen, waitFor, within } from '@testing-library/svelte';
import { tick } from 'svelte';
import { cleanup, render, showPage } from '@/test/draw.svelte';
import { part } from '@/test/parts';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import RelationManagers from '@/components/relation-managers/relation-managers.svelte';
import { english } from '@/test/catalog';
import { html, textOf } from '@/test/events';

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
});

beforeEach(() => {
    // The tables load once they scroll into view, which these tests never wait for.
    globalThis.IntersectionObserver = class {
        observe() {}
        disconnect() {}
    } as unknown as typeof IntersectionObserver;
    showPage('/admin/staff/1/edit', {
        panel: { path: '/admin', locale: 'en', catalogUrl: english },
        auth: { user: null },
        relationManagerBadges: {
            posts: { label: '12' },
            reviewed_posts: { label: '3', color: 'warning', tooltip: 'Awaiting review' },
        },
    });
});

const resource = {} as Resource;
const record = {} as ResourceRecord;
const posts = { name: 'posts', label: 'Posts', icon: 'newspaper' } as RelationManagerTab;
const reviews = { name: 'reviewed_posts', label: 'Reviews' } as RelationManagerTab;

describe('RelationManagers', () => {
    it('shows a lone manager as a section under its heading, with its badge', async () => {
        await render(() => part(RelationManagers, { tabs: [posts], resource, record }));
        expect(screen.queryByRole('tablist')).toBeNull();
        const section = screen.getByRole('region', { name: /^Posts\s*12$/ });
        expect(textOf(within(section).getByRole('heading', { level: 2 }))).toBe('Posts12');
        expect(within(section).getByText('Loading Posts…')).toBeTruthy();
    });

    it('gives each manager a tab with its badge, whose tooltip assistive technology reads', async () => {
        await render(() => part(RelationManagers, { tabs: [posts, reviews], resource, record }));
        expect(screen.getByRole('tab', { name: /^Posts\s*12$/ }).getAttribute('aria-selected')).toBe('true');
        expect(screen.getByRole('tab', { name: /^Reviews\s*3\s*Awaiting review$/ })).toBeTruthy();
        expect(screen.getByRole('tablist').getAttribute('data-variant')).toBe('line');
        const color = (count: string) =>
            screen.getByText(count).closest('[data-halogen-badge]')?.getAttribute('data-halogen-color');
        expect([color('12'), color('3')]).toEqual(['gray', 'warning']);
        expect(screen.queryByRole('heading')).toBeNull();
    });

    it("stacks a group's managers in its tab, each under its heading", async () => {
        const group = { name: 'writing', label: 'Writing', managers: [posts, reviews] } as RelationManagerTab;
        await render(() => part(RelationManagers, { tabs: [group], resource, record }));
        expect(screen.getByRole('tab', { name: 'Writing' })).toBeTruthy();
        expect(screen.getAllByRole('heading', { level: 2 })).toHaveLength(2);
        expect(screen.getByRole('heading', { name: /^Posts\s*12$/ })).toBeTruthy();
        expect(screen.getByRole('heading', { name: /^Reviews\s*3 Awaiting review$/ })).toBeTruthy();
    });

    it('loads the table of a tab that opens at once, wherever the page is scrolled, once the URL names it', async () => {
        const reload = vi.spyOn(router, 'reload').mockImplementation(() => {});
        const written: (() => void)[] = [];
        vi.spyOn(router, 'replace').mockImplementation((visit) => void written.push(() => visit.onFinish?.(visit)));
        await render(() => part(RelationManagers, { tabs: [posts, reviews], resource, record }));
        expect(reload).not.toHaveBeenCalled();
        await fireEvent.click(screen.getByRole('tab', { name: /^Reviews/ }));
        expect(written).toHaveLength(1);
        expect(reload, 'no reload starts from the URL without the tab').not.toHaveBeenCalled();
        written[0]();
        await tick();
        await waitFor(() =>
            expect(reload).toHaveBeenCalledWith(expect.objectContaining({ only: ['relationManager:reviewed_posts'] })),
        );
        expect(reload).toHaveBeenCalledTimes(1);
    });

    it('waits for the tab URL even when the observer reports its table visible', async () => {
        const visible: Element[] = [];
        globalThis.IntersectionObserver = class {
            constructor(private readonly report: IntersectionObserverCallback) {}
            observe(element: Element) {
                visible.push(element);
                this.report([{ isIntersecting: true } as IntersectionObserverEntry], this as never);
            }
            disconnect() {}
        } as unknown as typeof IntersectionObserver;
        const reload = vi.spyOn(router, 'reload').mockImplementation(() => {});
        const written: (() => void)[] = [];
        vi.spyOn(router, 'replace').mockImplementation((visit) => void written.push(() => visit.onFinish?.(visit)));
        await render(() => part(RelationManagers, { tabs: [posts, reviews], resource, record }));
        await waitFor(() =>
            expect(reload).toHaveBeenCalledWith(expect.objectContaining({ only: ['relationManager:posts'] })),
        );
        await fireEvent.click(screen.getByRole('tab', { name: /^Reviews/ }));
        await waitFor(() =>
            expect(visible.some((element) => element.contains(screen.getByText('Loading Reviews…')))).toBe(true),
        );
        expect(written).toHaveLength(1);
        expect(reload, 'no reload starts from the URL without the tab').toHaveBeenCalledTimes(1);
        written[0]();
        await tick();
        await waitFor(() =>
            expect(reload).toHaveBeenCalledWith(expect.objectContaining({ only: ['relationManager:reviewed_posts'] })),
        );
        expect(reload).toHaveBeenCalledTimes(2);
    });

    it("opens on the record's own tab when the managers' tabs follow it", async () => {
        await render(() =>
            part(RelationManagers, {
                tabs: [posts],
                resource,
                record,
                content: { label: 'Edit', children: html('<p>The form</p>') },
            }),
        );
        expect(screen.getByRole('tab', { name: 'Edit' }).getAttribute('aria-selected')).toBe('true');
        expect(screen.getByRole('tab', { name: /^Posts\s*12$/ })).toBeTruthy();
        expect(screen.getByText('The form')).toBeTruthy();
    });
});
