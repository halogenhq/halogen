import {
    describeError,
    type ActionModal as RecordModal,
    type FormStoreValues,
    type Notification,
    type Translator,
} from '@halogenhq/core';
import { HttpResponseError, type Page } from '@inertiajs/core';
import { http, usePage } from '@inertiajs/react';
import { useEffect, useState } from 'react';
import { useTranslator } from '@/lib/i18n';
import { toast } from '@/lib/toast';

/** What the modal shows of its record, once the page has sent it, for an action whose modal depends on the record. */
export type Loaded = { loading: boolean; modal?: RecordModal };

/**
 * The record's modal of the action whose endpoint `url` names the record and the action, when the modal `loads` it, as a
 * partial reload of the page: the list, or the record's edit or View page, each time the modal opens, as the record may
 * have changed since, or the edit page for a row of one of its relation managers. On a page that serves no modal, such
 * as a dashboard with a table widget, the resource's list at `modalFrom` serves it. A footer action's sends its parent's
 * input along.
 */
export function useRecordModal(
    loads: boolean,
    url: string,
    modalFrom: string | undefined,
    open: boolean,
    parentInput: FormStoreValues | undefined,
    onFailed: () => void,
): Loaded {
    const page = usePage();
    const t = useTranslator();
    const [loaded, setLoaded] = useState<Loaded>({ loading: loads });

    useEffect(() => {
        if (!loads || !open) return;
        setLoaded({ loading: true });
        const path = new URL(url, window.location.href).pathname;
        const [, key, name] = /\/([^/]+)\/actions\/([^/]+)$/.exec(path) ?? [];
        if (!key || !name) return;
        const query = new URLSearchParams({ action: decodeURIComponent(name), record: decodeURIComponent(key) });
        // A relation manager's row action names its manager, whose record the page then finds.
        const [, relation] = /\/relations\/([^/]+)\/[^/]+\/actions\/[^/]+$/.exec(path) ?? [];
        if (relation) query.set('relation', decodeURIComponent(relation));
        if (parentInput) query.set('input', JSON.stringify(parentInput));
        const controller = new AbortController();
        // Inertia's client, which sends the XSRF token and runs the app's request handlers.
        http.getClient()
            .request({
                method: 'get',
                url: `${new URL(modalFrom ?? page.url, window.location.href).pathname}?${query}`,
                headers: {
                    'X-Inertia': 'true',
                    ...(page.version ? { 'X-Inertia-Version': page.version } : {}),
                    'X-Inertia-Partial-Component': modalFrom ? 'Halogen/Resources/Index' : page.component,
                    'X-Inertia-Partial-Data': 'actionModal',
                },
                signal: controller.signal,
            })
            .then((response) => {
                // A page without the modal, such as the one that invalid parent input goes back to, failed.
                const { actionModal } = (JSON.parse(response.data) as Page<{ actionModal?: RecordModal }>).props;
                if (!actionModal) throw new Error('The page sent no modal.');
                setLoaded({ loading: false, modal: actionModal });
            })
            .catch((failure: unknown) => {
                if (controller.signal.aborted) return;
                void toast(refusal(t, failure));
                onFailed();
            });
        return () => controller.abort();
    }, [url, open]);

    return loaded;
}

/** The danger toast of a modal that the page didn't send: the policy's message of a `403`, or its status's. */
function refusal(t: Translator, failure: unknown): Notification {
    const status = failure instanceof HttpResponseError ? failure.response.status : 0;
    let message: string | undefined;
    if (failure instanceof HttpResponseError) {
        try {
            const page = JSON.parse(failure.response.data) as Page<{ error?: { message?: string } }>;
            message = page.props.error?.message;
        } catch {
            message = undefined;
        }
    }
    const { title, description } = describeError(t, status);
    return { status: 'danger', title, body: status === 403 && message ? message : description };
}
