// @vitest-environment jsdom
import { fireEvent, screen, waitFor } from '@testing-library/vue';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { h } from 'vue';
import { cleanup, render } from '@/test/draw';
import { after } from '@/test/after';
import Peek from '@/components/peek.vue';
import { getJson } from '@/lib/http';

vi.mock('@/lib/http', () => ({ getJson: vi.fn() }));

const answer = {
    infolist: {
        columns: { default: 1 },
        components: [{ component: 'TextEntry', name: 'title', label: 'Headline' }],
    },
    states: { values: { title: 'The first light' }, urls: {} },
};

const read = vi.mocked(getJson);

beforeEach(() => {
    read.mockReset().mockResolvedValue(answer);
});
afterEach(cleanup);

async function peek(url: string | undefined, beside = false) {
    return await render(() => h(Peek, { url, label: 'Post', beside }, () => 'First light'));
}

it('shows the value alone without a URL', async () => {
    await peek(undefined);
    expect(screen.getByText('First light')).toBeTruthy();
    expect(screen.queryByRole('button')).toBeNull();
});

it('refuses a URL that is no address', async () => {
    await peek('javascript:alert(1)');
    expect(screen.queryByRole('button')).toBeNull();
});

it('reads the record as the card first opens, and once', async () => {
    await peek('/admin/posts/1/peek');
    const trigger = screen.getByRole('button', { name: 'First light' });
    expect(read).not.toHaveBeenCalled();
    await fireEvent.click(trigger);
    expect(await screen.findByText('The first light')).toBeTruthy();
    expect(screen.getByRole('dialog', { name: 'Show more of Post' })).toBeTruthy();
    await fireEvent.keyDown(document.activeElement ?? document.body, { key: 'Escape' });
    await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
    await fireEvent.click(trigger);
    expect(await screen.findByText('The first light')).toBeTruthy();
    expect(read).toHaveBeenCalledTimes(1);
});

it('opens beside a value that holds a link', async () => {
    await peek('/admin/posts/2/peek', true);
    await fireEvent.click(screen.getByRole('button', { name: 'Show more of Post' }));
    expect(await screen.findByText('The first light')).toBeTruthy();
});

it('opens on the focus of the keyboard after a delay, and not as the focus leaves before', async () => {
    await peek('/admin/posts/3/peek');
    const trigger = screen.getByRole('button');
    const matches = trigger.matches.bind(trigger);
    vi.spyOn(trigger, 'matches').mockImplementation((selector) => selector === ':focus-visible' || matches(selector));
    vi.useFakeTimers();
    try {
        await after(() => trigger.focus());
        await after(() => trigger.blur());
        await after(() => vi.advanceTimersByTime(1000));
        expect(screen.queryByRole('dialog')).toBeNull();
        await after(() => trigger.focus());
        await after(() => vi.advanceTimersByTime(600));
    } finally {
        vi.useRealTimers();
    }
    expect(await screen.findByText('The first light')).toBeTruthy();
});

it('says that a record could not be loaded, and asks again as it opens again', async () => {
    read.mockRejectedValueOnce(new Error('offline'));
    await peek('/admin/posts/4/peek');
    const trigger = screen.getByRole('button');
    await fireEvent.click(trigger);
    expect((await screen.findByRole('alert')).textContent).toBe("Couldn't load this. Try again.");
    await fireEvent.click(trigger);
    await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
    await fireEvent.click(trigger);
    expect(await screen.findByText('The first light')).toBeTruthy();
});
