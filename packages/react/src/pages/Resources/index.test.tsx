// @vitest-environment jsdom
import type { SharedProps } from '@halogenhq/core';
import translations from '@halogenhq/core/lang/en.json';
import { usePage } from '@inertiajs/react';
import { cleanup, render, screen } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import Index from '@/pages/Resources/Index';

type LayoutArgs = Parameters<typeof Index.layout>[0];

beforeEach(() => {
    vi.mocked(usePage).mockReturnValue({
        url: '/admin/posts',
        props: { panel: { path: '/admin', locale: 'en' }, auth: { user: null }, translations },
    } as unknown as ReturnType<typeof usePage>);
});

afterEach(() => {
    cleanup();
    vi.mocked(usePage).mockRestore();
});

const props = (simple: boolean) =>
    ({
        panel: { path: '/admin', locale: 'en' },
        translations,
        resource: {
            slug: 'posts',
            modelLabel: 'post',
            navigationLabel: 'Posts',
            breadcrumbs: [],
            table: { importer: null, exporter: null },
        },
        canCreate: true,
        headerActions: [],
        actionStates: {},
        simple,
    }) as unknown as LayoutArgs & SharedProps;

describe('Index', () => {
    // P72 audits 3 and 14: the New button is as high as the header's other controls, and its label needs no icon.
    it.each([false, true])(
        'ends the header with a New button one control high, without an icon (simple: %s)',
        (simple) => {
            const [, layout] = Index.layout(props(simple));
            render(<>{layout.actions}</>);
            const create = screen.getByRole('link', { name: 'New post' });
            expect(create.className.split(' ')).toEqual(expect.arrayContaining(['h-8', 'h-control']));
            expect(create.querySelector('svg')).toBeNull();
        },
    );
});
