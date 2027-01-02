import { afterEach, expect, it, vi } from 'vitest';
import { hasLiveProp, isSocketLost, setSocketLost, subscribeToSocket } from './socket';

afterEach(() => setSocketLost(false));

it('tells each change of the socket once', () => {
    const heard = vi.fn();
    const stop = subscribeToSocket(heard);
    setSocketLost(false);
    expect(heard).not.toHaveBeenCalled();
    setSocketLost(true);
    setSocketLost(true);
    expect(heard).toHaveBeenCalledOnce();
    expect(isSocketLost()).toBe(true);
    stop();
});

it('feeds the props that the page lists as live', () => {
    const liveProps = { records: { channels: [] } } as unknown as Parameters<typeof hasLiveProp>[0]['liveProps'];
    expect(hasLiveProp({ liveProps }, ['records', 'tabCounts'])).toBe(true);
    expect(hasLiveProp({ liveProps }, ['queuedRuns'])).toBe(false);
    expect(hasLiveProp({}, ['records'])).toBe(false);
});
