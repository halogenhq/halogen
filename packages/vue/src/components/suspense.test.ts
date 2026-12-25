// @vitest-environment jsdom
import { screen } from '@testing-library/vue';
import { afterEach, expect, it, vi } from 'vitest';
import { h, nextTick } from 'vue';
import PartSuspense from '@/components/suspense.vue';
import { lazyPart } from '@/lib/lazy';
import { whenLoaded } from '@/lib/loading';
import { render } from '@/test/render';

afterEach(() => void vi.restoreAllMocks());

const Name = () => 'Name';

it('counts a boundary that shows its fallback as loading until its content shows', async () => {
    let load: (module: { default: typeof Name }) => void = () => {};
    const Field = lazyPart(() => new Promise<{ default: typeof Name }>((resolve) => (load = resolve)));
    expect(whenLoaded()).toBeUndefined();
    const { container } = render(() => () => h(PartSuspense, null, { default: () => h(Field), fallback: () => '…' }));
    expect(container.textContent).toBe('…');
    const loaded = whenLoaded();
    expect(loaded).toBeInstanceOf(Promise);
    load({ default: Name });
    await loaded;
    expect(container.textContent).toBe('Name');
    expect(whenLoaded()).toBeUndefined();
});

it("shows a notice in the place of a part whose code didn't load, which loads it again", async () => {
    vi.spyOn(window, 'reportError').mockImplementation(() => {});
    vi.spyOn(console, 'warn').mockImplementation(() => {});
    const load = vi.fn<() => Promise<{ default: typeof Name }>>();
    load.mockRejectedValueOnce(new Error('offline')).mockResolvedValue({ default: Name });
    const Field = lazyPart(load);
    const { container } = render(() => () => h(PartSuspense, null, { default: () => h(Field) }));
    const retry = await screen.findByRole('button', { name: 'Try again' });
    retry.click();
    await vi.waitFor(() => expect(container.textContent).toBe('Name'));
    expect(load).toHaveBeenCalledTimes(2);
    await nextTick();
});
