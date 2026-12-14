// @vitest-environment jsdom
import type { RelationManagerTab, Resource, ResourceRecord } from '@halogenhq/core';
import { router, usePage } from '@inertiajs/react';
import { act, cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import translations from '@halogenhq/core/lang/en.json';
import { RelationManagers } from '@/components/relation-managers/relation-managers';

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
    vi.mocked(usePage).mockReturnValue({
        url: '/admin/staff/1/edit',
        props: {
            panel: { locale: 'en' },
            auth: { user: null },
            translations,
            relationManagerBadges: {
                posts: { label: '12' },
                reviewed_posts: { label: '3', color: 'warning', tooltip: 'Awaiting review' },
            },
        },
    } as unknown as ReturnType<typeof usePage>);
});

const resource = {} as Resource;
const record = {} as ResourceRecord;
const posts = { name: 'posts', label: 'Posts', icon: 'newspaper' } as RelationManagerTab;
const reviews = { name: 'reviewed_posts', label: 'Reviews' } as RelationManagerTab;

describe('RelationManagers', () => {
    it('shows a lone manager as a section under its heading, with its badge', () => {
        render(<RelationManagers tabs={[posts]} resource={resource} record={record} />);
        expect(screen.queryByRole('tablist')).toBeNull();
        const section = screen.getByRole('region', { name: /^Posts\s*12$/ });
        expect(within(section).getByRole('heading', { level: 2 }).textContent).toBe('Posts12');
        expect(within(section).getByText('Loading Posts…')).toBeTruthy();
    });

    it('gives each manager a tab with its badge, whose tooltip assistive technology reads', () => {
        render(<RelationManagers tabs={[posts, reviews]} resource={resource} record={record} />);
        expect(screen.getByRole('tab', { name: /^Posts\s*12$/ }).getAttribute('aria-selected')).toBe('true');
        expect(screen.getByRole('tab', { name: /^Reviews\s*3\s*Awaiting review$/ })).toBeTruthy();
        expect(screen.getByRole('tablist').getAttribute('data-variant')).toBe('line');
        expect(screen.getByRole('tablist').className.split(' ')).toContain('tab-row');
        // P72 audits 7 and 13: a count is a status badge, as a list tab's is, in gray unless the badge names a color.
        const [plain, colored] = [screen.getByText('12'), screen.getByText('3')];
        expect(plain.className.split(' ')).toEqual(expect.arrayContaining(['status-badge', 'bg-gray-subtle']));
        expect(colored.className.split(' ')).toEqual(expect.arrayContaining(['status-badge', 'bg-warning-subtle']));
        expect(colored.hasAttribute('data-slot')).toBe(false);
        expect(screen.queryByRole('heading')).toBeNull();
    });

    it("stacks a group's managers in its tab, each under its heading", () => {
        const group = { name: 'writing', label: 'Writing', managers: [posts, reviews] } as RelationManagerTab;
        render(<RelationManagers tabs={[group]} resource={resource} record={record} />);
        expect(screen.getByRole('tab', { name: 'Writing' })).toBeTruthy();
        const headings = screen.getAllByRole('heading', { level: 2 }).map((heading) => heading.textContent);
        expect(headings).toEqual(['Posts12', 'Reviews3 Awaiting review']);
    });

    it('loads the table of a tab that opens at once, wherever the page is scrolled, once the URL names it', async () => {
        const reload = vi.spyOn(router, 'reload').mockImplementation(() => {});
        const written: (() => void)[] = [];
        vi.spyOn(router, 'replace').mockImplementation((visit) => void written.push(() => visit.onFinish?.(visit)));
        render(<RelationManagers tabs={[posts, reviews]} resource={resource} record={record} />);
        expect(reload).not.toHaveBeenCalled();
        fireEvent.click(screen.getByRole('tab', { name: /^Reviews/ }));
        expect(written).toHaveLength(1);
        expect(reload, 'no reload starts from the URL without the tab').not.toHaveBeenCalled();
        act(() => written[0]());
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
        render(<RelationManagers tabs={[posts, reviews]} resource={resource} record={record} />);
        await waitFor(() =>
            expect(reload).toHaveBeenCalledWith(expect.objectContaining({ only: ['relationManager:posts'] })),
        );
        fireEvent.click(screen.getByRole('tab', { name: /^Reviews/ }));
        await waitFor(() =>
            expect(visible.some((element) => element.contains(screen.getByText('Loading Reviews…')))).toBe(true),
        );
        expect(written).toHaveLength(1);
        expect(reload, 'no reload starts from the URL without the tab').toHaveBeenCalledTimes(1);
        act(() => written[0]());
        await waitFor(() =>
            expect(reload).toHaveBeenCalledWith(expect.objectContaining({ only: ['relationManager:reviewed_posts'] })),
        );
        expect(reload).toHaveBeenCalledTimes(2);
    });

    it("opens on the record's own tab when the managers' tabs follow it", () => {
        render(
            <RelationManagers
                tabs={[posts]}
                resource={resource}
                record={record}
                content={{ label: 'Edit', children: <p>The form</p> }}
            />,
        );
        expect(screen.getByRole('tab', { name: 'Edit' }).getAttribute('aria-selected')).toBe('true');
        expect(screen.getByRole('tab', { name: /^Posts\s*12$/ })).toBeTruthy();
        expect(screen.getByText('The form')).toBeTruthy();
    });
});
