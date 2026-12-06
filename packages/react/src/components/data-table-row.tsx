import type { EntryStates, Infolist, ResourcesIndexProps } from '@halogenhq/core';
import type { Page } from '@inertiajs/core';
import { http, usePage } from '@inertiajs/react';
import { useEffect, useState } from 'react';
import { InfolistRenderer } from '@/components/infolist-renderer';
import { Skeleton } from '@/components/ui/skeleton';
import { useTranslator } from '@/lib/i18n';

type ExpansionProps = {
    id: string;
    infolist: Infolist;
    /** The list's URL. */
    url: string;
    /** The key of the record, which the list's `expand` names. */
    recordKey: string;
    /** The record's title, which names what loads. */
    title: string;
};

/**
 * What a row shows as it expands: the table's `expansion` infolist, whose entries' states load as the list's optional
 * `expansion` prop, which the server reads for the record that `expand` names, through a partial request that leaves
 * the page as it is.
 */
export function RowExpansion({ id, infolist, url, recordKey, title }: ExpansionProps) {
    const t = useTranslator();
    const { version } = usePage();
    const [states, setStates] = useState<EntryStates | null>(null);
    const [failed, setFailed] = useState(false);

    useEffect(() => {
        setStates(null);
        setFailed(false);
        const controller = new AbortController();
        // Inertia's client, which sends the XSRF token and runs the app's request handlers.
        http.getClient()
            .request({
                method: 'get',
                url: `${url}?${new URLSearchParams({ expand: recordKey })}`,
                headers: {
                    'X-Inertia': 'true',
                    ...(version ? { 'X-Inertia-Version': version } : {}),
                    'X-Inertia-Partial-Component': 'Halogen/Resources/Index',
                    'X-Inertia-Partial-Data': 'expansion',
                },
                signal: controller.signal,
            })
            .then((response) => {
                const { expansion } = (JSON.parse(response.data) as Page<ResourcesIndexProps>).props;
                if (expansion) setStates(expansion);
                else setFailed(true);
            })
            .catch(() => {
                if (!controller.signal.aborted) setFailed(true);
            });
        return () => controller.abort();
    }, [url, recordKey]);

    return (
        <div id={id} className="px-3 py-4 whitespace-normal">
            {states ? (
                <InfolistRenderer infolist={infolist} record={states.values} entryUrls={states.urls} />
            ) : failed ? (
                <p role="alert" className="text-sm text-muted-foreground">
                    {t('table.expand.failed')}
                </p>
            ) : (
                <div role="status" aria-label={t('table.expand.loading', { title })} className="flex flex-col gap-2">
                    <Skeleton className="h-4 w-1/4" />
                    <Skeleton className="h-4 w-3/4" />
                </div>
            )}
        </div>
    );
}
