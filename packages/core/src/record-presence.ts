import type { PresenceChannel } from 'pusher-js';
import { FIELD_FOCUS } from './broadcast-events';
import type { FormField } from './components';
import type { Broadcasting, FieldFocus, PresenceMember } from './contract.gen';
import { fieldFocus } from './form-values';
import type { Realtime } from './realtime';

// How long a focus shows without word from its user, who tells it again while they stay in the field.
export const FOCUS_TIMEOUT = 30_000;
export const FOCUS_REFRESH = 20_000;

// The Pusher protocol's code for a client event that the server refuses, as one whose app allows none.
const CLIENT_EVENT_REFUSED = 4301;

export type PresenceSnapshot = {
    // The others who have the record open, in the order they came.
    members: PresenceMember[];
    // Those of them in the field, the same function until one comes, goes or moves.
    focusedOn: (path: string) => PresenceMember[];
};

export type RecordPresence = {
    subscribe: (listener: () => void) => () => void;
    // The same object until something changes.
    getSnapshot: () => PresenceSnapshot;
    // `id` is the user's key.
    member: (id: unknown) => PresenceMember | undefined;
    // Joins the record's presence `channel` until the function that it returns runs.
    join: (broadcasting: Broadcasting, channel: string) => () => void;
    // Tells the others which of the form's `fields` the user is in, or with `null` that they left it.
    focus: (fields: FormField[], name: string | null) => void;
};

type Member = { id: string; info: PresenceMember };

// Who else has a record open in its edit form, and the field each of them is in (S-CA-03), on the record's presence
// channel, which the panel authorizes as the record's own. The focus travels as a client event between browsers,
// through Reverb alone, and carries a field's path, never its value: a field that some of the others may not see tells
// nothing (see `fieldFocus`). Where the server allows no client events, the first refusal turns the focus off, and the
// members still show.
export function createRecordPresence(realtime: Realtime): RecordPresence {
    const listeners = new Set<() => void>();
    let members: Member[] = [];
    let focused: ReadonlyMap<string, string> = new Map();
    let snapshot = shown(members, focused);
    let channel: PresenceChannel | null = null;
    let allowed = true;
    // The path the others last heard of, which a refresh tells again and a restricted field clears.
    let sent: string | null = null;

    const show = (nextMembers: Member[], nextFocused: ReadonlyMap<string, string>) => {
        members = nextMembers;
        focused = nextFocused;
        snapshot = shown(members, focused);
        listeners.forEach((listener) => listener());
    };
    const without = (id: string) => new Map([...focused].filter(([member]) => member !== id));

    const tell = (path: string | null) => {
        if (!allowed || !channel?.subscribed) return;
        channel.trigger(FIELD_FOCUS, { path } satisfies FieldFocus);
        sent = path;
    };

    // Binds to the channel until the function that it returns runs.
    const listen = (joined: PresenceChannel) => {
        const expiries = new Map<string, ReturnType<typeof setTimeout>>();
        const others = () => {
            const list: Member[] = [];
            joined.members.each((member: Member) => {
                if (member.id !== joined.members.myID) list.push(member);
            });
            return list;
        };
        const came = () => show(others(), focused);
        const gone = (member: { id: string }) => show(others(), without(member.id));
        const moved = ({ path }: FieldFocus, metadata?: { user_id?: string }) => {
            const id = metadata?.user_id;
            if (!id) return;
            clearTimeout(expiries.get(id));
            if (!path) return show(members, without(id));
            show(members, new Map(focused).set(id, path));
            expiries.set(
                id,
                setTimeout(() => show(members, without(id)), FOCUS_TIMEOUT),
            );
        };
        joined.bind('pusher:subscription_succeeded', came);
        joined.bind('pusher:member_added', came);
        joined.bind('pusher:member_removed', gone);
        joined.bind(FIELD_FOCUS, moved);
        return () => {
            joined.unbind('pusher:subscription_succeeded', came);
            joined.unbind('pusher:member_added', came);
            joined.unbind('pusher:member_removed', gone);
            joined.unbind(FIELD_FOCUS, moved);
            for (const expiry of expiries.values()) clearTimeout(expiry);
        };
    };

    return {
        subscribe: (listener) => {
            listeners.add(listener);
            return () => listeners.delete(listener);
        },
        getSnapshot: () => snapshot,
        member: (id) => members.find((member) => member.id === String(id))?.info,
        join: (broadcasting, name) => {
            let left = false;
            let leave = () => {};
            void realtime.connect(broadcasting).then((client) => {
                if (left) return;
                const joined = client.subscribe(`presence-${name}`) as PresenceChannel;
                channel = joined;
                const stop = listen(joined);
                const refused = (error: { data?: { code?: number } }) => {
                    if (error?.data?.code === CLIENT_EVENT_REFUSED) allowed = false;
                };
                client.connection.bind('error', refused);
                leave = () => {
                    stop();
                    client.connection.unbind('error', refused);
                    client.unsubscribe(joined.name);
                    if (channel === joined) channel = null;
                };
            });
            // A user who stays in a field tells the others again before their focus times out.
            const refresh = setInterval(() => {
                if (sent !== null) tell(sent);
            }, FOCUS_REFRESH);
            return () => {
                left = true;
                clearInterval(refresh);
                leave();
                sent = null;
                show([], new Map());
            };
        },
        focus: (fields, name) => {
            const payload = fieldFocus(fields, name);
            if (payload) {
                if (payload.path !== sent) tell(payload.path);
            } else if (sent !== null) {
                tell(null);
            }
        },
    };
}

function shown(members: Member[], focused: ReadonlyMap<string, string>): PresenceSnapshot {
    return {
        members: members.map(({ info }) => info),
        focusedOn: (path) => members.filter(({ id }) => focused.get(id) === path).map(({ info }) => info),
    };
}

// What a live record form tells each field's heading, by the control's `id`. `review` opens the choice between the
// user's value and the one that another user saved. The collaborative fields' documents sync under the record's URL and
// presence channel.
export type LiveFields = {
    focusedOn: (id: string) => PresenceMember[];
    conflictOf: (id: string) => { by?: PresenceMember } | undefined;
    review: () => void;
    record: { url: string; presence: string };
};
