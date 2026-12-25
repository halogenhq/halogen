// @vitest-environment jsdom
import type { Component, CustomFieldProps, FieldOptions, FormStore, ResourceRecord } from '@halogenhq/core';
import {
    defineHalogenElement,
    registerHalogenComponent,
    registerHalogenElement,
    registerHalogenIcon,
} from '@halogenhq/core/registry';
import type { HttpRequestConfig } from '@inertiajs/core';
import { http } from '@inertiajs/vue3';
import { fireEvent, screen, waitFor } from '@testing-library/vue';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { defineComponent, h } from 'vue';
import { cleanup, render } from '@/test/draw';
import FormRenderer from '@/components/form/form-renderer.vue';
import HostComponent from '@/components/host-component.vue';
import Icon from '@/components/icon.vue';
import { useFormStore } from '@/lib/use-form-store';
import { opened } from '@/test/form';
import { loadHostComponent } from '@/lib/registry';

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
    vi.unstubAllGlobals();
});

type Point = { lat: number; lng: number };

function PointPicker({ props, value, onChange, controlId }: CustomFieldProps<{ center: [number, number] }>) {
    const point = value as Point | null;
    return h(
        'button',
        {
            id: controlId,
            type: 'button',
            onClick: () => onChange({ lat: props.center[0], lng: props.center[1] }),
        },
        point ? `${point.lat},${point.lng}` : 'Pick',
    );
}
registerHalogenComponent('PointPicker', () => Promise.resolve({ default: PointPicker }));

const picker = {
    component: 'PointPicker',
    custom: 'field',
    name: 'location',
    label: 'Location',
    required: false,
    helperText: 'Where it takes place.',
    props: { center: [21, 105] },
} as Component;

// Each render's `options`.
const received: FieldOptions[] = [];

function TopicPicker({ controlId, value, onChange, options }: CustomFieldProps<null, string[]>) {
    received.push(options);
    return h(
        'button',
        { id: controlId, type: 'button', onClick: () => onChange([...(value ?? []), '9']) },
        (value ?? []).join(','),
    );
}
registerHalogenComponent('TopicPicker', () => Promise.resolve({ default: TopicPicker }));

class TopicTags extends HTMLElement {
    #options?: FieldOptions;
    set options(options: FieldOptions) {
        this.#options = options;
    }
    get options() {
        return this.#options!;
    }
}
registerHalogenElement('TopicTags', 'forge-topic-tags', async () =>
    customElements.define('forge-topic-tags', TopicTags),
);

const topics = {
    component: 'TopicPicker',
    custom: 'field',
    name: 'topics',
    label: 'Topics',
    required: false,
    props: null,
} as Component;

// The requests of a field's options, each answered with one option.
function serveOptions() {
    const request = vi
        .fn<(config: HttpRequestConfig) => Promise<object>>()
        .mockResolvedValue({ status: 200, data: '[{"value":"7","label":"Rust"}]', headers: {} });
    vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
    return () => request.mock.calls.map(([config]) => [config.method, config.url, config.params]);
}

async function renderForm(schema: Component[], record?: ResourceRecord) {
    const latest: { current?: FormStore } = {};
    const Form = defineComponent(() => {
        const store = useFormStore(() => ({ components: schema, operation: record ? 'edit' : 'create', record }));
        latest.current = store;
        return () => h(FormRenderer, { store, resourceUrl: '/admin/meetups' });
    });
    await render(() => h(Form));
    return opened(latest.current!);
}

describe('the host registry', () => {
    it('renders a host field by its loader with its typed props, and writes its value to the form store', async () => {
        const store = await renderForm([picker]);
        const control = await screen.findByLabelText('Location');
        expect(screen.getByText('Where it takes place.')).toBeTruthy();
        expect(store.current.values.location).toBeNull();

        await fireEvent.click(control);
        expect(store.current.values.location).toEqual({ lat: 21, lng: 105 });
        expect(control.textContent).toBe('21,105');
    });

    it("starts a host field from the record's value", async () => {
        await renderForm([picker], { id: 1, location: { lat: 10, lng: 106 } } as ResourceRecord);
        expect((await screen.findByLabelText('Location')).textContent).toBe('10,106');
    });

    it("gives a host field in a list's items its options, under the items' path, the same as its value changes", async () => {
        const requests = serveOptions();
        received.length = 0;
        const speakers = {
            component: 'Repeater',
            name: 'speakers',
            label: 'Speakers',
            required: false,
            default: [],
            columns: {},
            children: [topics],
        } as Component;
        await renderForm([speakers], { id: 1, speakers: [{ topics: ['7'] }] } as ResourceRecord);
        await fireEvent.click(await screen.findByLabelText('Topics'));
        await waitFor(() => expect(screen.getByLabelText('Topics').textContent).toBe('7,9'));
        expect(received.length).toBeGreaterThan(1);
        expect(new Set(received).size).toBe(1);

        const [options] = received;
        expect(await options.search('ru')).toEqual([{ value: '7', label: 'Rust' }]);
        expect(await options.labels(['7', '9'])).toEqual([{ value: '7', label: 'Rust' }]);
        const url = '/admin/meetups/fields/speakers.topics/options';
        expect(requests()).toEqual([
            ['get', url, { search: 'ru' }],
            ['get', url, { values: ['7', '9'] }],
        ]);
    });

    it("gives a host field's custom element its options as a property", async () => {
        const requests = serveOptions();
        // As on a page whose asset modules have loaded, the element is defined and renders with the form.
        await defineHalogenElement('TopicTags');
        await renderForm([{ ...topics, component: 'TopicTags' } as Component]);
        const element = document.querySelector<TopicTags>('forge-topic-tags');
        expect(element).toBeInstanceOf(TopicTags);
        expect(await element!.options.search('ru')).toEqual([{ value: '7', label: 'Rust' }]);
        await element!.options.labels(['7']);
        const url = '/admin/meetups/fields/topics/options';
        expect(requests()).toEqual([
            ['get', url, { search: 'ru' }],
            ['get', url, { values: ['7'] }],
        ]);
    });

    it('shows a component that no asset module registers as unknown', async () => {
        vi.spyOn(window, 'reportError').mockImplementation(() => {});
        await renderForm([{ ...picker, component: 'Missing' } as Component]);
        expect(screen.getByRole('alert').textContent).toBe(
            "Unknown component MissingThis part didn't load. Reload the page.",
        );
    });

    it('shows a component whose code fails to load as unknown, and loads it again on request', async () => {
        vi.spyOn(window, 'reportError').mockImplementation(() => {});
        const load = vi.fn().mockRejectedValueOnce(new Error('404')).mockResolvedValue({ default: PointPicker });
        registerHalogenComponent('BrokenPicker', load);
        await renderForm([{ ...picker, name: 'venue', component: 'BrokenPicker' } as Component, picker]);

        expect((await screen.findByRole('alert')).textContent).toContain(
            "This part didn't load. Check your connection and try again.",
        );
        await fireEvent.click(screen.getByLabelText('Location'));

        await fireEvent.click(screen.getByRole('button', { name: 'Try again' }));
        await waitFor(() => expect(screen.getAllByLabelText('Location')).toHaveLength(2));
        expect(screen.queryByRole('alert')).toBeNull();
        expect(screen.getAllByLabelText('Location').map((control) => control.textContent)).toEqual(['Pick', '21,105']);
        expect(load).toHaveBeenCalledTimes(2);
    });

    it('keeps what a component throws in its place, and draws it again on request', async () => {
        const failures = vi.fn((event: ErrorEvent) => event.preventDefault());
        window.addEventListener('error', failures);
        let broken = true;
        registerHalogenComponent('Gauge', () =>
            Promise.resolve({
                default: () => {
                    if (broken) throw new Error('no reading');
                    return h('p', null, '42 sales');
                },
            }),
        );
        await render(() => [h(HostComponent, { name: 'Gauge', props: {} }), h('p', 'Beside it')]);
        expect((await screen.findByRole('alert')).textContent).toContain(
            "Failed component GaugeThis part stopped working. Try again, or reload the page. The browser's console has the error.",
        );
        expect(failures.mock.calls.map(([event]) => (event.error as Error).message)).toEqual(['no reading']);
        window.removeEventListener('error', failures);
        expect(screen.getByText('Beside it')).toBeTruthy();

        broken = false;
        await fireEvent.click(screen.getByRole('button', { name: 'Try again' }));
        expect(await screen.findByText('42 sales')).toBeTruthy();
    });

    it('renders a component whose code has loaded in the first commit, with no fallback (UX-051)', async () => {
        registerHalogenComponent('ReadingTime', () =>
            Promise.resolve({ default: ({ minutes }: { minutes: number }) => h('p', null, [minutes, ' min read']) }),
        );
        await loadHostComponent('ReadingTime');
        await render(() =>
            h(HostComponent, { name: 'ReadingTime', props: { minutes: 6 } }, { fallback: () => h('p', 'Loading') }),
        );
        expect(screen.queryByText('Loading')).toBeNull();
        expect(screen.getByText('6 min read')).toBeTruthy();
    });

    it('draws a custom icon from the node that its asset module registers, and leaves an unregistered one empty', async () => {
        vi.stubGlobal('reportError', vi.fn());
        registerHalogenIcon('forge-anvil', [['path', { d: 'M4.5 7.5h15v3h-15z', fill: 'currentColor' }]]);
        const { container } = await render(() => [
            h(Icon, { name: 'custom:forge-anvil', class: 'size-4' }),
            h(Icon, { name: 'custom:missing' }),
        ]);
        const [anvil, missing] = container.querySelectorAll('svg');
        expect(anvil.getAttribute('aria-hidden')).toBe('true');
        expect(anvil.classList.contains('size-4')).toBe(true);
        expect(anvil.getAttribute('viewBox')).toBe('0 0 24 24');
        expect(anvil.querySelector('path')?.getAttribute('d')).toBe('M4.5 7.5h15v3h-15z');
        expect(missing.childElementCount).toBe(0);
    });
});
