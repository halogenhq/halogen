// @vitest-environment jsdom
import { HALOGEN_CHANGE } from '@halogenhq/core';
import { defineHalogenElement, registerHalogenComponent, registerHalogenElement } from '@halogenhq/core/registry';
import { fireEvent, screen } from '@testing-library/svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { createRawSnippet, tick } from 'svelte';
import HostComponent from '@/components/host-component.svelte';
import { loadHostComponent } from '@/lib/registry';
import ReadingTime from '@/test/reading-time.svelte';
import { render } from '@/test/render';

afterEach(() => void vi.restoreAllMocks());

const fallback = createRawSnippet(() => ({ render: () => '<p>Loading</p>' }));
const draw = (name: string, props: object = { read: () => 6 }) => render(HostComponent, { name, props, fallback });

describe("a host's component", () => {
    it('draws its fallback until its code has loaded, and nothing in its place once it has', async () => {
        registerHalogenComponent('ReadingTime', async () => ({ default: ReadingTime }));
        const { unmount } = draw('ReadingTime');
        expect(screen.getByText('Loading')).toBeTruthy();
        expect(await screen.findByText('6 min read')).toBeTruthy();
        expect(screen.queryByText('Loading')).toBeNull();
        unmount();

        await loadHostComponent('ReadingTime');
        draw('ReadingTime', { read: () => 7 });
        await tick();
        expect(screen.getByText('7 min read')).toBeTruthy();
    });

    it('shows as unknown when no asset module registers it', async () => {
        vi.spyOn(window, 'reportError').mockImplementation(() => {});
        draw('Missing');
        expect((await screen.findByRole('alert')).textContent).toBe(
            "Unknown component Missing This part didn't load. Reload the page.",
        );
        expect(screen.queryByRole('button')).toBeNull();
    });

    it('shows as unknown when its code fails to load, and loads it again on request', async () => {
        vi.spyOn(window, 'reportError').mockImplementation(() => {});
        const load = vi.fn().mockRejectedValueOnce(new Error('404')).mockResolvedValue({ default: ReadingTime });
        registerHalogenComponent('Broken', load);
        draw('Broken');
        expect((await screen.findByRole('alert')).textContent).toContain(
            "This part didn't load. Check your connection and try again.",
        );
        await fireEvent.click(screen.getByRole('button', { name: 'Try again' }));
        expect(await screen.findByText('6 min read')).toBeTruthy();
        expect(screen.queryByRole('alert')).toBeNull();
        expect(load).toHaveBeenCalledTimes(2);
    });

    it('keeps what it throws in its place, and draws it again on request', async () => {
        const failures = vi.fn((event: ErrorEvent) => event.preventDefault());
        window.addEventListener('error', failures);
        let broken = true;
        registerHalogenComponent('Gauge', async () => ({ default: ReadingTime }));
        const read = () => {
            if (broken) throw new Error('no reading');
            return 42;
        };
        draw('Gauge', { read });
        expect((await screen.findByRole('alert')).textContent).toContain(
            "Failed component Gauge This part stopped working. Try again, or reload the page. The browser's console has the error.",
        );
        expect(failures.mock.calls.map(([event]) => (event.error as Error).message)).toEqual(['no reading']);
        window.removeEventListener('error', failures);
        broken = false;
        await fireEvent.click(screen.getByRole('button', { name: 'Try again' }));
        expect(await screen.findByText('42 min read')).toBeTruthy();
    });

    it('stays drawn when a listener of its own throws', async () => {
        const caught = vi.fn((event: Event) => event.preventDefault());
        window.addEventListener('error', caught, { once: true });
        const onclick = () => {
            throw new Error('no network');
        };
        registerHalogenComponent('Fetch', async () => ({ default: ReadingTime }));
        draw('Fetch', { read: () => 6, onclick });
        const button = await screen.findByText('6 min read');
        await fireEvent.click(button);
        expect(caught).toHaveBeenCalledOnce();
        expect(screen.queryByRole('alert')).toBeNull();
        expect(screen.getByText('6 min read')).toBe(button);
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
        const props = $state({ controlId: 'note', props: { text: 'Old links keep working.' }, onChange, onBlur });
        draw('Notice', props);
        await tick();
        const element = screen.getByText<Notice>('Old links keep working.');
        expect(element.tagName).toBe('FORGE-NOTICE');
        expect(element.connected).toEqual({ text: 'Old links keep working.' });
        expect([element.controlId, element.id]).toEqual(['note', '']);

        await fireEvent(element, new CustomEvent(HALOGEN_CHANGE, { detail: 7 }));
        expect(onChange).toHaveBeenCalledExactlyOnceWith(7);
        await fireEvent.focusOut(element);
        expect(onBlur).toHaveBeenCalledOnce();
        props.props = { text: 'They moved.' };
        await tick();
        expect(element.textContent).toBe('They moved.');
    });

    it('renders as unknown when its module defines no such tag', async () => {
        vi.spyOn(window, 'reportError').mockImplementation(() => {});
        draw('Undefined');
        expect((await screen.findByRole('alert')).textContent).toContain('Undefined');
    });
});
