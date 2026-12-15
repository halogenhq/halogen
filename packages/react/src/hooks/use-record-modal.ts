import {
    describeError,
    endSession,
    errorMessage,
    fieldErrors,
    isUnauthenticated,
    type ActionModal,
    type FormValues,
    type Notification,
    type Translator,
} from '@halogenhq/core';
import { HttpResponseError } from '@inertiajs/core';
import { useEffect, useEffectEvent, useState } from 'react';
import { getJson } from '@/lib/http';
import { useTranslator } from '@/lib/i18n';
import { toast } from '@/lib/toast';

// What the modal shows of its record, once the server has answered, for an action whose modal depends on the record.
export type Loaded = { loading: boolean; modal?: ActionModal };

type Options = {
    // Whether the modal depends on its record, or else shows nothing of it.
    loads: boolean;
    // The resource's URL, or a relation manager's, under which the record's `action-modal` answers the modal.
    resourceUrl: string;
    // The action's name, a footer action's after its parent's, as `publish.schedule-post`.
    action: string;
    // The route key of the record that the action runs on.
    key: string | undefined;
    open: boolean;
    // A footer action's: the input of the modal that it opens from, which the server validates first.
    parentInput?: FormValues;
    // Runs when the server answers no modal, which closes it.
    onFailed: () => void;
    // A footer action's: the server's errors in `parentInput`, by field.
    onInvalid?: (errors: Record<string, string>) => void;
};

// A runner keeps one modal for all its actions, so what an earlier one read isn't this one's.
const UNREAD: Loaded = { loading: false };

// The record's modal of `action` on the record `key`, when the modal `loads` it, from
// `GET {resourceUrl}/{key}/action-modal`, each time the modal opens, as the record may have changed since. The server
// authorizes it as the run, so a refusal shows its message as a toast, and a footer action's invalid parent input shows
// its fields' errors in the parent's modal through `onInvalid`.
export function useRecordModal({
    loads,
    resourceUrl,
    action,
    key,
    open,
    parentInput,
    onFailed,
    onInvalid,
}: Options): Loaded {
    const t = useTranslator();
    const [loaded, setLoaded] = useState<Loaded>({ loading: true });
    const input = useEffectEvent(() => parentInput && { input: JSON.stringify(parentInput) });
    const fail = useEffectEvent((failure: unknown) => {
        const errors = fieldErrors(failure);
        if (errors && onInvalid) onInvalid(errors);
        else if (isUnauthenticated(failure)) endSession();
        else void toast(refusal(t, failure));
        onFailed();
    });

    useEffect(() => {
        if (!loads || !open || key === undefined) return;
        setLoaded({ loading: true });
        const controller = new AbortController();
        const url = `${resourceUrl}/${encodeURIComponent(key)}/action-modal`;
        getJson<ActionModal>(url, { params: { action, ...input() }, signal: controller.signal })
            .then((modal) => setLoaded({ loading: false, modal }))
            .catch((failure: unknown) => {
                if (!controller.signal.aborted) fail(failure);
            });
        return () => controller.abort();
    }, [loads, resourceUrl, action, key, open]);

    return loads ? loaded : UNREAD;
}

// The danger toast of a modal that the server didn't answer: the policy's message of a `403`, or its status's.
function refusal(t: Translator, failure: unknown): Notification {
    const status = failure instanceof HttpResponseError ? failure.response.status : 0;
    const { title, description } = describeError(t, status);
    return { status: 'danger', title, body: (status === 403 && errorMessage(failure)) || description };
}
