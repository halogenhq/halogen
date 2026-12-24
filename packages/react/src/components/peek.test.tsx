// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { Peek } from '@/components/peek';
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

function peek(url: string | undefined, beside = false) {
    return render(
        <Peek url={url} label="Post" beside={beside}>
            First light
        </Peek>,
    );
}

it('shows the value alone without a URL', () => {
    peek(undefined);
    expect(screen.getByText('First light')).toBeTruthy();
    expect(screen.queryByRole('button')).toBeNull();
});

it('refuses a URL that is no address', () => {
    peek('javascript:alert(1)');
    expect(screen.queryByRole('button')).toBeNull();
});

it('reads the record as the card first opens, and once', async () => {
    peek('/admin/posts/1/peek');
    const trigger = screen.getByRole('button', { name: 'First light' });
    expect(read).not.toHaveBeenCalled();
    fireEvent.click(trigger);
    expect(await screen.findByText('The first light')).toBeTruthy();
    expect(screen.getByRole('dialog', { name: 'Show more of Post' })).toBeTruthy();
    fireEvent.keyDown(document.activeElement ?? document.body, { key: 'Escape' });
    await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
    fireEvent.click(trigger);
    expect(await screen.findByText('The first light')).toBeTruthy();
    expect(read).toHaveBeenCalledTimes(1);
});

it('opens beside a value that holds a link', async () => {
    peek('/admin/posts/2/peek', true);
    fireEvent.click(screen.getByRole('button', { name: 'Show more of Post' }));
    expect(await screen.findByText('The first light')).toBeTruthy();
});

it('opens on the focus of the keyboard after a delay, and not as the focus leaves before', async () => {
    peek('/admin/posts/3/peek');
    const trigger = screen.getByRole('button');
    const matches = trigger.matches.bind(trigger);
    vi.spyOn(trigger, 'matches').mockImplementation((selector) => selector === ':focus-visible' || matches(selector));
    vi.useFakeTimers();
    try {
        act(() => trigger.focus());
        act(() => trigger.blur());
        act(() => vi.advanceTimersByTime(1000));
        expect(screen.queryByRole('dialog')).toBeNull();
        act(() => trigger.focus());
        act(() => vi.advanceTimersByTime(600));
    } finally {
        vi.useRealTimers();
    }
    expect(await screen.findByText('The first light')).toBeTruthy();
});

it('says that a record could not be loaded, and asks again as it opens again', async () => {
    read.mockRejectedValueOnce(new Error('offline'));
    peek('/admin/posts/4/peek');
    const trigger = screen.getByRole('button');
    fireEvent.click(trigger);
    expect((await screen.findByRole('alert')).textContent).toBe("Couldn't load this. Try again.");
    fireEvent.click(trigger);
    await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
    fireEvent.click(trigger);
    expect(await screen.findByText('The first light')).toBeTruthy();
});
