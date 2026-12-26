// @vitest-environment jsdom
import { contextOffers } from '@halogenhq/core/assistant-context';
import { usePage } from '@inertiajs/react';
import { cleanup, renderHook } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';
import { usePageOffer } from '@/components/assistant/page-offer';

vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<typeof import('@inertiajs/react')>()),
    usePage: vi.fn(),
}));

afterEach(cleanup);

function show(component: string, props: object) {
    cleanup();
    vi.mocked(usePage).mockReturnValue({ component, props } as unknown as ReturnType<typeof usePage>);
    renderHook(() => usePageOffer());
}

const list = {
    slug: 'meetups/12/agenda-items',
    navigationLabel: 'Agenda items',
    recordRouteKeyName: 'id',
    recordTitleAttribute: 'title',
};

function shared() {
    return contextOffers().map(({ type, resource, label, read }) => ({ type, resource, label, sent: read() }));
}

it('offers the list or the record of a resource that is open to the assistant, under its parent', () => {
    show('Halogen/Resources/Index', { resource: { ...list, openToAi: true } });
    expect(shared()).toEqual([
        {
            type: 'list',
            resource: 'agenda-items',
            label: 'Agenda items',
            sent: { type: 'list', resource: 'agenda-items', parent: '12', query: '' },
        },
    ]);
    show('Halogen/Resources/Edit', { resource: { ...list, openToAi: true }, record: { id: 7, title: 'Opening' } });
    expect(shared()).toEqual([
        {
            type: 'record',
            resource: 'agenda-items',
            label: 'Opening',
            sent: { type: 'record', resource: 'agenda-items', parent: '12', key: '7' },
        },
    ]);
});

it("offers nothing on the pages of a resource that isn't open to the assistant", () => {
    show('Halogen/Resources/Index', { resource: list });
    expect(shared()).toEqual([]);
    show('Halogen/Resources/View', { resource: list, record: { id: 7, title: 'Opening' } });
    expect(shared()).toEqual([]);
});
