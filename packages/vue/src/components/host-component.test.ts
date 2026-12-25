// @vitest-environment jsdom
import { HALOGEN_CHANGE } from '@halogenhq/core';
import { defineHalogenElement, registerHalogenComponent, registerHalogenElement } from '@halogenhq/core/registry';
import { fireEvent, screen } from '@testing-library/vue';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { h, nextTick, reactive, type Component } from 'vue';
import HostComponent from '@/components/host-component.vue';
import { loadHostComponent } from '@/lib/registry';
import { render } from '@/test/render';

afterEach(() => void vi.restoreAllMocks());

const loading = { fallback: () => h('p', 'Loading') };
const draw = (name: string, props: object = {}) =>
    render(() => () => [h(HostComponent, { name, props }, loading), h('p', 'Beside it')]);

const minutes = (read: () => number): Component => ({ render: () => h('p', `${read()} min read`) });

describe("a host's component", () => {
    it('draws its fallback until its code has loaded, and nothing in its place once it has', async () => {
        registerHalogenComponent('ReadingTime', async () => ({
            default: {
                props: ['minutes'],
                render: ({ minutes }: { minutes: number }) => h('p', `${minutes} min read`),
            },
        }));
        const { unmount } = draw('ReadingTime', { minutes: 6 });
        expect(screen.getByText('Loading')).toBeTruthy();
        expect(await screen.findByText('6 min read')).toBeTruthy();
        expect(screen.queryByText('Loading')).toBeNull();
        unmount();

        await loadHostComponent('ReadingTime');
        draw('ReadingTime', { minutes: 7 });
        await nextTick();
        expect(screen.getByText('7 min read')).toBeTruthy();
    });

    it('shows as unknown when no asset module registers it', async () => {
        vi.spyOn(window, 'reportError').mockImplementation(() => {});
        draw('Missing');
        expect((await screen.findByRole('alert')).textContent).toBe(
            "Unknown component MissingThis part didn't load. Reload the page.",
        );
        expect(screen.queryByRole('button')).toBeNull();
    });

    it('shows as unknown when its code fails to load, and loads it again on request', async () => {
        vi.spyOn(window, 'reportError').mockImplementation(() => {});
        const load = vi
            .fn()
            .mockRejectedValueOnce(new Error('404'))
            .mockResolvedValue({ default: minutes(() => 8) });
        registerHalogenComponent('Broken', load);
        draw('Broken');
        expect((await screen.findByRole('alert')).textContent).toContain(
            "This part didn't load. Check your connection and try again.",
        );
        await fireEvent.click(screen.getByRole('button', { name: 'Try again' }));
        expect(await screen.findByText('8 min read')).toBeTruthy();
        expect(screen.queryByRole('alert')).toBeNull();
        expect(load).toHaveBeenCalledTimes(2);
    });

    it('keeps what it throws in its place, and draws it again on request', async () => {
        const failures = vi.fn((event: ErrorEvent) => event.preventDefault());
        window.addEventListener('error', failures);
        let broken = true;
        registerHalogenComponent('Gauge', async () => ({
            default: minutes(() => {
                if (broken) throw new Error('no reading');
                return 42;
            }),
        }));
        draw('Gauge');
        expect((await screen.findByRole('alert')).textContent).toContain(
            "Failed component GaugeThis part stopped working. Try again, or reload the page. The browser's console has the error.",
        );
        expect(failures.mock.calls.map(([event]) => (event.error as Error).message)).toEqual(['no reading']);
        window.removeEventListener('error', failures);
        expect(screen.getByText('Beside it')).toBeTruthy();
        broken = false;
        await fireEvent.click(screen.getByRole('button', { name: 'Try again' }));
        expect(await screen.findByText('42 min read')).toBeTruthy();
    });

    it('stays drawn when a listener of its own throws', async () => {
        vi.spyOn(console, 'warn').mockImplementation(() => {});
        const caught = vi.fn((event: Event) => event.preventDefault());
        window.addEventListener('error', caught, { once: true });
        const onClick = () => {
            throw new Error('no network');
        };
        registerHalogenComponent('Fetch', async () => ({
            default: { render: () => h('button', { onClick }, 'Fetch') },
        }));
        draw('Fetch');
        const button = await screen.findByText('Fetch');
        await fireEvent.click(button);
        expect(caught).toHaveBeenCalledOnce();
        expect(screen.queryByRole('alert')).toBeNull();
        expect(screen.getByText('Fetch')).toBe(button);
    });
});

class Notice extends HTMLElement {
    #props?: { text: string };
    // What `id` and the props were as the element connected.
    connected?: unknown;
    controlId?: string;
    set props(props: { text: string }) {
        this.#props = props;
        this.textContent = props.text;
    }
    get props() {
        return this.#props!;
    }
    connectedCallback() {
        this.connected = this.#props;
    }
}
registerHalogenElement('Notice', 'forge-notice', async () => customElements.define('forge-notice', Notice));
registerHalogenElement('Undefined', 'forge-undefined', () => Promise.resolve());

describe('a custom element', () => {
    it('takes its props as properties before it connects, and tells of its change and its blur', async () => {
        await defineHalogenElement('Notice');
        const onChange = vi.fn();
        const onBlur = vi.fn();
        const props = reactive({ id: 'note', props: { text: 'Old links keep working.' }, onChange, onBlur });
        draw('Notice', props);
        await nextTick();
        const element = screen.getByText<Notice>('Old links keep working.');
        expect(element.tagName).toBe('FORGE-NOTICE');
        expect(element.connected).toEqual({ text: 'Old links keep working.' });
        expect([element.controlId, element.id]).toEqual(['note', '']);

        await fireEvent(element, new CustomEvent(HALOGEN_CHANGE, { detail: 7 }));
        expect(onChange).toHaveBeenCalledExactlyOnceWith(7);
        await fireEvent.focusOut(element);
        expect(onBlur).toHaveBeenCalledOnce();
        props.props = { text: 'They moved.' };
        await nextTick();
        expect(element.textContent).toBe('They moved.');
    });

    it('renders as unknown when its module defines no such tag', async () => {
        vi.spyOn(window, 'reportError').mockImplementation(() => {});
        draw('Undefined');
        expect((await screen.findByRole('alert')).textContent).toContain('Undefined');
    });
});
