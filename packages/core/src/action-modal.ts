import { HttpResponseError } from '@inertiajs/core';
import type { ActionModal, Notification } from './contract.gen';
import { describeError } from './errors';
import type { FormValues } from './form-values';
import type { Translator } from './i18n';
import { sameItems } from './json';
import { endSession } from './session-ended';
import { errorMessage, fieldErrors, isUnauthenticated, requestJson } from './writes';

// What the modal shows of its record, once the server has answered.
type LoadedRecord = { loading: boolean; modal?: ActionModal };

// With the `signal` that aborts as the modal closes, for the question whether it's the user that its run may ask first.
export type LoadedModal = LoadedRecord & { signal: AbortSignal };

export type ActionModalOptions = {
    // The resource's URL, or a relation manager's, under which the record's `action-modal` answers the modal.
    resourceUrl: string;
    // The action's name, a footer action's after its parent's, as `publish.schedule-post`.
    action: string;
    // The route key of the record that the action runs on, none for an action that runs on no record.
    key?: string;
    // Whether the modal shows something of its record: it depends on the record, or a link opened it.
    loads: boolean;
    open: boolean;
    // A footer action's: the input of the modal that it opens from, which the server validates first.
    parentInput?: FormValues;
    t: Translator;
    notify: (notification: Notification) => void;
    // Runs when the server answers no modal, which closes it.
    onFailed: () => void;
    // A footer action's: the server's errors in `parentInput`, by field.
    onInvalid?: (errors: Record<string, string>) => void;
};

type ActionModalSession = {
    subscribe: (listener: () => void) => () => void;
    // The same object until something changes.
    getSnapshot: () => LoadedModal;
    // A renderer sets them after each of its renders.
    setOptions: (options: ActionModalOptions) => void;
    // Once the modal is drawn, until the function that it returns runs.
    start: () => () => void;
};

// A runner keeps one modal for all its actions, so what an earlier one read isn't this one's.
const UNREAD: LoadedRecord = { loading: false };

// The modal of an action that depends on its record, or that a link opens, from
// `GET {resourceUrl}/{key}/action-modal`, read each time the modal opens, as the record may have changed since. The
// server authorizes it as the run, so a refusal shows its message as a toast, and a footer action's invalid parent input
// shows its fields' errors in the parent's modal (`onInvalid`).
export function createActionModal(initial: ActionModalOptions): ActionModalSession {
    const listeners = new Set<() => void>();
    let options = initial;
    let loaded: LoadedRecord = { loading: true };
    let closing = new AbortController();
    let isOpen = false;
    const draw = (): LoadedModal => ({ ...(options.loads ? loaded : UNREAD), signal: closing.signal });
    let shown = draw();
    let drawn = [options.loads, loaded, closing];
    // The read in flight, and the record and action that it reads.
    let reading: { target: string; controller: AbortController } | null = null;
    let started = false;

    const publish = () => {
        const next = [options.loads, loaded, closing];
        if (sameItems(next, drawn)) return;
        drawn = next;
        shown = draw();
        listeners.forEach((listener) => listener());
    };
    const show = (next: LoadedRecord) => {
        loaded = next;
        publish();
    };
    const fail = (failure: unknown) => {
        const { t, notify, onFailed, onInvalid } = options;
        const errors = fieldErrors(failure);
        if (errors && onInvalid) onInvalid(errors);
        else if (isUnauthenticated(failure)) endSession(failure);
        else notify(refusal(t, failure));
        onFailed();
    };
    const read = (key: string) => {
        const { resourceUrl, action, parentInput } = options;
        const controller = new AbortController();
        if (!loaded.loading) show({ loading: true });
        requestJson<ActionModal>({
            method: 'get',
            url: `${resourceUrl}/${encodeURIComponent(key)}/action-modal`,
            params: { action, ...(parentInput && { input: JSON.stringify(parentInput) }) },
            signal: controller.signal,
        })
            .then((modal) => {
                if (!controller.signal.aborted) show({ loading: false, modal });
            })
            .catch((failure: unknown) => {
                if (!controller.signal.aborted) fail(failure);
            });
        return controller;
    };
    // Reads as the modal opens, or as it shows another record or action, and drops the read as it closes.
    const follow = () => {
        const { loads, open, key, resourceUrl, action } = options;
        const wasOpen = isOpen;
        isOpen = started && open;
        if (wasOpen && !isOpen) closing.abort();
        else if (isOpen && closing.signal.aborted) closing = new AbortController();
        const next =
            started && loads && open && key !== undefined
                ? { key, target: JSON.stringify([resourceUrl, action, key]) }
                : null;
        if (next?.target === reading?.target) return;
        reading?.controller.abort();
        reading = next && { target: next.target, controller: read(next.key) };
    };

    return {
        subscribe: (listener) => {
            listeners.add(listener);
            return () => listeners.delete(listener);
        },
        getSnapshot: () => shown,
        setOptions: (next) => {
            options = next;
            follow();
            publish();
        },
        start: () => {
            started = true;
            follow();
            publish();
            return () => {
                started = false;
                follow();
            };
        },
    };
}

// The danger toast of a modal that the server didn't answer: the policy's message of a `403`, or its status's.
function refusal(t: Translator, failure: unknown): Notification {
    const status = failure instanceof HttpResponseError ? failure.response.status : 0;
    const { title, description } = describeError(t, status);
    return { status: 'danger', title, body: (status === 403 && errorMessage(failure)) || description };
}
