// @vitest-environment jsdom
import { contextOffers } from '@halogenhq/core/assistant-context';
import { defineComponent, h, nextTick } from 'vue';
import { afterEach, expect, it } from 'vitest';
import { usePageOffer } from '@/components/assistant/page-offer';
import { cleanup, render, showPage } from '@/test/draw';
import { page } from '@/test/page';

afterEach(cleanup);

const Page = defineComponent({
    setup() {
        usePageOffer();
        return () => null;
    },
});

async function show(component: string, props: Record<string, unknown>) {
    cleanup();
    showPage('/admin', props);
    page.component = component;
    await render(() => h(Page));
    await nextTick();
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

it('offers the list or the record of a resource that is open to the assistant, under its parent', async () => {
    await show('Halogen/Resources/Index', { resource: { ...list, openToAi: true } });
    expect(shared()).toEqual([
        {
            type: 'list',
            resource: 'agenda-items',
            label: 'Agenda items',
            sent: { type: 'list', resource: 'agenda-items', parent: '12', query: '' },
        },
    ]);
    await show('Halogen/Resources/Edit', {
        resource: { ...list, openToAi: true },
        record: { id: 7, title: 'Opening' },
    });
    expect(shared()).toEqual([
        {
            type: 'record',
            resource: 'agenda-items',
            label: 'Opening',
            sent: { type: 'record', resource: 'agenda-items', parent: '12', key: '7' },
        },
    ]);
});

it("offers nothing on the pages of a resource that isn't open to the assistant", async () => {
    await show('Halogen/Resources/Index', { resource: list });
    expect(shared()).toEqual([]);
    await show('Halogen/Resources/View', { resource: list, record: { id: 7, title: 'Opening' } });
    expect(shared()).toEqual([]);
});
