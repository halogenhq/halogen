import { HttpResponseError } from '@inertiajs/core';
import type { ActionModal, Notification } from './contract.gen';
import { describeError } from './errors';
import type { FormValues } from './form-values';
import type { Translator } from './i18n';
import { endSession } from './session-ended';
import { errorMessage, fieldErrors, isUnauthenticated, requestJson } from './writes';

// What the modal shows of its record, once the server has answered.
export type LoadedModal = { loading: boolean; modal?: ActionModal };

export type ActionModalOptions = {
    // The resource's URL, or a relation manager's, under which the record's `action-modal` answers the modal.
    resourceUrl: string;
    // The action's name, a footer action's after its parent's, as `publish.schedule-post`.
    action: string;
    // The route key of the record that the action runs on.
    key: string;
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
    // Each time the modal opens, as the record may have changed since. The function that it returns aborts the read.
    load: () => () => void;
};

// The modal of an action that depends on its record, or that a link opens, from
// `GET {resourceUrl}/{key}/action-modal`. The server authorizes it as the run, so a refusal shows its message as a
// toast, and a footer action's invalid parent input shows its fields' errors in the parent's modal (`onInvalid`).
export function createActionModal(initial: ActionModalOptions): ActionModalSession {
    const listeners = new Set<() => void>();
    let options = initial;
    let snapshot: LoadedModal = { loading: true };

    const show = (next: LoadedModal) => {
        snapshot = next;
        listeners.forEach((listener) => listener());
    };
    const fail = (failure: unknown) => {
        const { t, notify, onFailed, onInvalid } = options;
        const errors = fieldErrors(failure);
        if (errors && onInvalid) onInvalid(errors);
        else if (isUnauthenticated(failure)) endSession();
        else notify(refusal(t, failure));
        onFailed();
    };

    return {
        subscribe: (listener) => {
            listeners.add(listener);
            return () => listeners.delete(listener);
        },
        getSnapshot: () => snapshot,
        setOptions: (next) => {
            options = next;
        },
        load: () => {
            const { resourceUrl, action, key, parentInput } = options;
            const controller = new AbortController();
            if (!snapshot.loading) show({ loading: true });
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
            return () => controller.abort();
        },
    };
}

// The danger toast of a modal that the server didn't answer: the policy's message of a `403`, or its status's.
function refusal(t: Translator, failure: unknown): Notification {
    const status = failure instanceof HttpResponseError ? failure.response.status : 0;
    const { title, description } = describeError(t, status);
    return { status: 'danger', title, body: (status === 403 && errorMessage(failure)) || description };
}
