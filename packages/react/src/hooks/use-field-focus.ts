// Who else has a record open in its edit form, and the field each of them is in (S-CA-03), on the record's presence
// channel, which the panel authorizes as the record's own. The focus travels as a client event between browsers,
// through Reverb alone, and carries a field's path, never its value.
import {
    FIELD_FOCUS,
    fieldFocus,
    type Broadcasting,
    type FieldFocus,
    type FormField,
    type PresenceMember,
} from '@halogenhq/core';
import type { PresenceChannel } from 'pusher-js';
import { useEffect, useEffectEvent, useRef, useState } from 'react';
import { connectRealtime } from '@/lib/realtime';

/** How long a focus shows without word from its user, who tells it again while they stay in the field. */
const FOCUS_TIMEOUT = 30_000;
const FOCUS_REFRESH = 20_000;

/** The Pusher protocol's code for a client event that the server refuses, as one whose app allows none. */
const CLIENT_EVENT_REFUSED = 4301;

export type Presence = {
    /** The others who have the record open, in the order they came. */
    members: PresenceMember[];
    /** The user on the channel whose key is `id`, if they are there. */
    member: (id: unknown) => PresenceMember | undefined;
    /** The others in the field whose path is `path`. */
    focusedOn: (path: string) => PresenceMember[];
    /** Tells the others that the user entered the field `name`, or left the field they were in with `null`. */
    focus: (name: string | null) => void;
};

type Member = { id: string; info: PresenceMember };

/**
 * Joins the presence channel `channel` of the record that a form edits, in a panel that `broadcasting` connects, and
 * leaves it with the page. The others see the user's avatar on the field they are in until they leave it or the page,
 * or for `FOCUS_TIMEOUT` without word. A field among `fields` that some of the others may not see tells nothing (see
 * `fieldFocus`). Where the server allows no client events, the first refusal turns the focus off, and the members
 * still show.
 */
export function useFieldFocus(
    broadcasting: Broadcasting | null | undefined,
    channel: string | null | undefined,
    fields: FormField[],
): Presence {
    const [members, setMembers] = useState<Member[]>([]);
    const [focused, setFocused] = useState<ReadonlyMap<string, string>>(() => new Map());
    const subscription = useRef<PresenceChannel | null>(null);
    const allowed = useRef(true);
    // The path the others last heard of, which a refresh tells again and a restricted field clears.
    const sent = useRef<string | null>(null);
    const expiries = useRef(new Map<string, ReturnType<typeof setTimeout>>());

    // Each visit brings the settings anew, which leave the channel joined while they name the same server.
    const server = broadcasting?.key;
    const connect = useEffectEvent(() => connectRealtime(broadcasting!));
    useEffect(() => {
        if (!server || !channel) return;
        let left = false;
        const name = `presence-${channel}`;
        const unfocus = (id: string) =>
            setFocused((current) => {
                if (!current.has(id)) return current;
                const next = new Map(current);
                next.delete(id);
                return next;
            });
        const timers = expiries.current;
        let cleanup = () => {};
        void connect().then((client) => {
            if (left) return;
            const presence = client.subscribe(name) as PresenceChannel;
            subscription.current = presence;
            const others = () => {
                const list: Member[] = [];
                presence.members.each((member: Member) => {
                    if (member.id !== presence.members.myID) list.push(member);
                });
                return list;
            };
            const joined = () => setMembers(others());
            const gone = (member: { id: string }) => {
                setMembers(others());
                unfocus(member.id);
            };
            const focus = (payload: FieldFocus, metadata?: { user_id?: string }) => {
                const id = metadata?.user_id;
                if (!id) return;
                clearTimeout(timers.get(id));
                if (!payload.path) {
                    unfocus(id);
                    return;
                }
                const path = payload.path;
                setFocused((current) => new Map(current).set(id, path));
                timers.set(
                    id,
                    setTimeout(() => unfocus(id), FOCUS_TIMEOUT),
                );
            };
            const refused = (error: { data?: { code?: number } }) => {
                if (error?.data?.code === CLIENT_EVENT_REFUSED) allowed.current = false;
            };
            presence.bind('pusher:subscription_succeeded', joined);
            presence.bind('pusher:member_added', joined);
            presence.bind('pusher:member_removed', gone);
            presence.bind(FIELD_FOCUS, focus);
            client.connection.bind('error', refused);
            cleanup = () => {
                presence.unbind('pusher:subscription_succeeded', joined);
                presence.unbind('pusher:member_added', joined);
                presence.unbind('pusher:member_removed', gone);
                presence.unbind(FIELD_FOCUS, focus);
                client.connection.unbind('error', refused);
                client.unsubscribe(name);
            };
        });
        return () => {
            left = true;
            cleanup();
            subscription.current = null;
            sent.current = null;
            for (const timer of timers.values()) clearTimeout(timer);
            timers.clear();
            setMembers([]);
            setFocused(new Map());
        };
    }, [server, channel]);

    const tell = (payload: FieldFocus) => {
        if (!allowed.current || !subscription.current?.subscribed) return;
        subscription.current.trigger(FIELD_FOCUS, payload);
        sent.current = payload.path;
    };

    // A user who stays in a field tells the others again before their focus times out.
    useEffect(() => {
        const timer = setInterval(() => {
            if (sent.current !== null) tell({ path: sent.current });
        }, FOCUS_REFRESH);
        return () => clearInterval(timer);
    }, []);

    const shown = members.map(({ info }) => info);
    return {
        members: shown,
        member: (id) => members.find((member) => member.id === String(id))?.info,
        focusedOn: (path) => members.filter(({ id }) => focused.get(id) === path).map(({ info }) => info),
        focus: (name) => {
            const payload = fieldFocus(fields, name);
            if (payload) {
                if (payload.path !== sent.current) tell(payload);
            } else if (sent.current !== null) {
                tell({ path: null });
            }
        },
    };
}

/** A field's box: its `Field`, or the `FieldSet` of a group of controls, such as a radio's. */
const FIELD = '[data-slot="field"], [data-slot="field-set"]';

/**
 * The field among `names`, a form's own fields, that holds `target`, an element of the form `root`: the nearest field
 * around it whose heading names one of them by its control's id (`data-field-control`), so that a field of a
 * repeater's item tells the repeater's own name. A heading precedes its field's control, so the first heading in a
 * field's box is its own.
 */
export function fieldOf(target: Element, root: Element, names: ReadonlySet<string>): string | null {
    for (
        let node = target.closest(FIELD);
        node && root.contains(node);
        node = node.parentElement?.closest(FIELD) ?? null
    ) {
        const id = node.querySelector('[data-field-control]')?.getAttribute('data-field-control');
        if (id && names.has(id)) return id;
    }
    return null;
}
