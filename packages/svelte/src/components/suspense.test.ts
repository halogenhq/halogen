// @vitest-environment jsdom
import { followVersion } from '@halogenhq/core';
import { screen } from '@testing-library/svelte';
import { tick } from 'svelte';
import { afterEach, expect, it, vi } from 'vitest';
import { lazyPart, loadParts } from '@/lib/lazy';
import { whenLoaded } from '@/lib/loading';
import Lazy from '@/test/lazy.svelte';
import Name from '@/test/named.svelte';
import { render } from '@/test/render';

afterEach(() => void vi.restoreAllMocks());

const text = (container: HTMLElement) => container.textContent?.trim();

it('counts a boundary that shows its fallback as loading until its content shows', async () => {
    let load: (module: { default: typeof Name }) => void = () => {};
    const Part = lazyPart(() => new Promise<{ default: typeof Name }>((resolve) => (load = resolve)), 'Name');
    expect(whenLoaded()).toBeUndefined();
    const { container } = render(Lazy, { Part });
    await tick();
    expect(text(container)).toBe('…');
    const loaded = whenLoaded();
    expect(loaded).toBeInstanceOf(Promise);
    load({ default: Name });
    await loaded;
    expect(text(container)).toBe('Name');
    expect(whenLoaded()).toBeUndefined();
});

it('draws a part whose code has loaded at once', async () => {
    const Part = lazyPart(() => Promise.resolve({ default: Name }), 'Loaded');
    await loadParts((name) => name === 'Loaded');
    expect(text(render(Lazy, { Part }).container)).toBe('Name');
});

it("shows a notice in the place of a part whose code didn't load, which loads it again", async () => {
    vi.spyOn(window, 'reportError').mockImplementation(() => {});
    const load = vi.fn<() => Promise<{ default: typeof Name }>>();
    load.mockRejectedValueOnce(new Error('offline')).mockResolvedValue({ default: Name });
    const { container } = render(Lazy, { Part: lazyPart(load, 'Name') });
    const retry = await screen.findByRole('button', { name: 'Try again' });
    expect(whenLoaded()).toBeUndefined();
    retry.click();
    await vi.waitFor(() => expect(text(container)).toBe('Name'));
    expect(load).toHaveBeenCalledTimes(2);
});

it('offers to reload once the server has updated the panel', async () => {
    vi.spyOn(window, 'reportError').mockImplementation(() => {});
    const stop = followVersion(vi.fn());
    render(Lazy, { Part: lazyPart(() => Promise.reject<{ default: typeof Name }>(new Error('404')), 'Name') });
    await screen.findByRole('button', { name: 'Try again' });
    // As Inertia tells of a server that runs another version of the panel.
    const detail = { url: new URL(window.location.href), versionChange: true };
    document.dispatchEvent(new CustomEvent('inertia:location', { detail, cancelable: true }));
    await tick();
    expect(screen.getByRole('alert').textContent).toMatch(/The panel was updated\s*Reload the page to go on\./);
    expect(screen.getByRole('button', { name: 'Reload page' })).toBeTruthy();
    expect(screen.queryByRole('button', { name: 'Try again' })).toBeNull();
    stop();
});
