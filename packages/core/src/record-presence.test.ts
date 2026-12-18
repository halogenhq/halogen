import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { FIELD_FOCUS } from './broadcast-events';
import type { FormField } from './components';
import type { Broadcasting, PresenceMember } from './contract.gen';
import type { Realtime } from './realtime';
import { createRecordPresence, FOCUS_REFRESH, FOCUS_TIMEOUT, type RecordPresence } from './record-presence';

const broadcasting = { key: 'key' } as Broadcasting;
const person = (name: string) => ({ name }) as PresenceMember;
const field = (name: string, rest: object = {}) =>
    ({ component: 'TextInput', name, label: name, required: false, ...rest }) as FormField;
const fields = [field('title'), field('slug'), field('fee', { visibleTo: true })];

// A presence channel of the Pusher protocol, whose events the test fires.
function server() {
    const bound = new Map<string, (data: never, metadata?: never) => void>();
    const online = new Map([['1', person('Ann')]]);
    const binds = (prefix: string) => ({
        bind: (event: string, callback: (data: never) => void) => bound.set(prefix + event, callback),
        unbind: (event: string) => bound.delete(prefix + event),
    });
    const channel = {
        ...binds(''),
        name: 'presence-halogen.admin.posts.7',
        subscribed: true,
        trigger: vi.fn(),
        members: {
            myID: '1',
            each: (visit: (member: { id: string; info: PresenceMember }) => void) =>
                online.forEach((info, id) => visit({ id, info })),
        },
    };
    const client = { subscribe: vi.fn(() => channel), unsubscribe: vi.fn(), connection: binds('connection:') };
    const fire = (event: string, data?: unknown, metadata?: unknown) =>
        bound.get(event)?.(data as never, metadata as never);
    return {
        realtime: { connect: async () => client } as unknown as Realtime,
        channel,
        client,
        bound,
        fire,
        comes: (id: string, name: string) => {
            online.set(id, person(name));
            fire('pusher:member_added');
        },
        goes: (id: string) => {
            online.delete(id);
            fire('pusher:member_removed', { id });
        },
        moves: (id: string, path: string | null) => fire(FIELD_FOCUS, { path }, { user_id: id }),
    };
}

const names = (members: PresenceMember[]) => members.map(({ name }) => name);

let on: ReturnType<typeof server>;
let presence: RecordPresence;
let leave = () => {};

beforeEach(async () => {
    vi.useFakeTimers();
    on = server();
    presence = createRecordPresence(on.realtime);
    leave = presence.join(broadcasting, 'halogen.admin.posts.7');
    await vi.advanceTimersByTimeAsync(0);
});

afterEach(() => {
    leave();
    if (vi.isFakeTimers()) vi.runOnlyPendingTimers();
    vi.useRealTimers();
});

describe('createRecordPresence', () => {
    it('shows the others in the order they came, and the field that each is in', () => {
        const listener = vi.fn();
        presence.subscribe(listener);
        expect(on.client.subscribe).toHaveBeenCalledExactlyOnceWith('presence-halogen.admin.posts.7');
        on.comes('2', 'Bao');
        on.comes('3', 'Chi');
        expect(names(presence.getSnapshot().members)).toEqual(['Bao', 'Chi']);
        expect(presence.member(3)).toEqual(person('Chi'));

        on.moves('3', 'title');
        const shown = presence.getSnapshot();
        expect(names(shown.focusedOn('title'))).toEqual(['Chi']);
        expect(presence.getSnapshot(), 'the same object until something changes').toBe(shown);
        on.moves('3', null);
        expect(presence.getSnapshot().focusedOn('title')).toEqual([]);

        on.moves('2', 'slug');
        on.goes('2');
        expect(names(presence.getSnapshot().members)).toEqual(['Chi']);
        expect(presence.getSnapshot().focusedOn('slug')).toEqual([]);
        expect(listener).toHaveBeenCalledTimes(6);
    });

    it('forgets a focus that its user stops telling', () => {
        on.comes('2', 'Bao');
        on.moves('2', 'title');
        vi.advanceTimersByTime(FOCUS_TIMEOUT - 1);
        on.moves('2', 'title');
        vi.advanceTimersByTime(FOCUS_TIMEOUT - 1);
        expect(names(presence.getSnapshot().focusedOn('title'))).toEqual(['Bao']);
        vi.advanceTimersByTime(1);
        expect(presence.getSnapshot().focusedOn('title')).toEqual([]);
    });

    it('tells the others of each field once, again while the user stays, and nothing of a restricted one', () => {
        const told = () => on.channel.trigger.mock.calls.map(([, { path }]) => path);
        presence.focus(fields, 'title');
        presence.focus(fields, 'title');
        expect(told()).toEqual(['title']);
        vi.advanceTimersByTime(FOCUS_REFRESH);
        expect(told()).toEqual(['title', 'title']);
        presence.focus(fields, 'fee');
        expect(told(), 'a restricted field only clears the last one').toEqual(['title', 'title', null]);
        vi.advanceTimersByTime(FOCUS_REFRESH);
        expect(told()).toHaveLength(3);
    });

    it('tells nothing more once the server refuses client events', () => {
        on.fire('connection:error', { data: { code: 4301 } });
        presence.focus(fields, 'title');
        expect(on.channel.trigger).not.toHaveBeenCalled();
    });

    it('leaves the channel with its members, even one that the connection opens after', async () => {
        on.comes('2', 'Bao');
        leave();
        expect(on.client.unsubscribe).toHaveBeenCalledExactlyOnceWith('presence-halogen.admin.posts.7');
        expect(on.bound.size).toBe(0);
        expect(presence.getSnapshot().members).toEqual([]);

        on.client.subscribe.mockClear();
        presence.join(broadcasting, 'halogen.admin.posts.8')();
        await vi.advanceTimersByTimeAsync(0);
        expect(on.client.subscribe).not.toHaveBeenCalled();
    });
});
