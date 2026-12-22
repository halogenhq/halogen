import { colorClass, recordKey, type SelectOption, type SelectTable } from '@halogenhq/core';
import type { ListParams } from '@halogenhq/core/table';
import { useEffect, useMemo, useRef, useState } from 'react';
import { controlSurface } from '@/components/fields/control-state';
import type { Related } from '@/components/fields/select-relationship';
import { DIALOG_BODY, ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
import { DataTable } from '@/components/table/data-table';
import type { EmbeddedTable } from '@/components/table/data-table-props';
import { Button } from '@/components/ui/button';
import { DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { Skeleton } from '@/components/ui/skeleton';
import { cn } from '@/lib/cn';
import { getJson } from '@/lib/http';
import { useTranslator } from '@/lib/i18n';
import { modalWidth } from '@/lib/modal-width';

type Props = {
    // The select's endpoint, whose query string takes the table's state, as a list's does.
    url: string;
    params: Related['params'];
    title: string;
    chosen: SelectOption[];
    multiple: boolean;
    // What a multiple select holds at most.
    maxItems: number | null;
    // They show but can't be chosen.
    disabledOptions: string[];
    onChosen: (options: SelectOption[]) => void;
    // Runs once the modal's closing animation has ended.
    onClosed: () => void;
};

// The table of the related resource over the records that the select offers, whose search, sort, filters, tab and page
// stay in the modal, so the page and its form keep theirs. The choices stay too as the table moves on.
export function TableSelectDialog({
    url,
    params,
    title,
    chosen,
    multiple,
    maxItems,
    disabledOptions,
    onChosen,
    onClosed,
}: Props) {
    const t = useTranslator();
    const heading = useRef<HTMLHeadingElement>(null);
    const [open, setOpen] = useState(true);
    const [choices, setChoices] = useState(chosen);
    const { table, loading, failed, visit } = useSelectTable(url, params);

    const choose = (options: SelectOption[], selected: boolean) => {
        const keys = options.map((option) => option.value);
        setChoices((current) => {
            const others = current.filter((choice) => !keys.includes(choice.value));
            if (!selected) return others;
            if (!multiple) return options.slice(-1);
            return [
                ...current,
                ...options.filter((option) => !current.some(({ value }) => value === option.value)),
            ].slice(0, maxItems ?? undefined);
        });
    };

    return (
        // A dialog renders in place, so the page's form would hold the table's inputs: the body holds it instead.
        <ResponsiveDialog
            container={document.body}
            open={open}
            onOpenChange={setOpen}
            onOpenChangeComplete={(next: boolean) => !next && onClosed()}
        >
            <ResponsiveDialogContent className={modalWidth(null, '5xl')} initialFocus={() => heading.current}>
                <DialogHeader className="pe-8">
                    <DialogTitle ref={heading} tabIndex={-1} className="outline-none">
                        {title}
                    </DialogTitle>
                </DialogHeader>
                <div className={DIALOG_BODY}>
                    {table && (
                        <ChoiceTable
                            table={table}
                            loading={loading}
                            visit={visit}
                            choices={choices}
                            multiple={multiple}
                            disabledOptions={disabledOptions}
                            onChoose={choose}
                        />
                    )}
                    {failed && (
                        <p role="alert" className="text-sm text-destructive">
                            {t('forms.fields.select.table_failed')}
                        </p>
                    )}
                    {!table && !failed && <Skeleton className="h-96 w-full" />}
                </div>
                <DialogFooter className="sm:items-center">
                    <p role="status" className="min-w-0 truncate text-sm text-muted-foreground sm:me-auto">
                        {multiple
                            ? maxItems === null
                                ? t('table.selection.count', { count: choices.length })
                                : t('forms.fields.select.table_count', { count: choices.length, max: maxItems })
                            : choices[0]?.label}
                    </p>
                    <Button
                        type="button"
                        variant="outline"
                        className={cn('h-control', controlSurface)}
                        onClick={() => setOpen(false)}
                    >
                        {t('actions.cancel')}
                    </Button>
                    <Button
                        type="button"
                        className={cn('h-control', colorClass('primary', 'solid'))}
                        onClick={() => {
                            onChosen(choices);
                            setOpen(false);
                        }}
                    >
                        {t('forms.fields.select.table_choose')}
                    </Button>
                </DialogFooter>
            </ResponsiveDialogContent>
        </ResponsiveDialog>
    );
}

// The table stays as it is while the next page of it loads, and after one that failed to.
function useSelectTable(url: string, params: Related['params']) {
    const [query, setQuery] = useState<ListParams>({});
    const [table, setTable] = useState<SelectTable>();
    const [state, setState] = useState<'loading' | 'loaded' | 'failed'>('loading');
    const sent = JSON.stringify({ ...query, ...params });

    useEffect(() => {
        setState('loading');
        const controller = new AbortController();
        getJson<SelectTable>(url, { params: JSON.parse(sent) as Record<string, unknown>, signal: controller.signal })
            .then((table) => {
                setTable(table);
                setState('loaded');
            })
            .catch(() => {
                if (!controller.signal.aborted) setState('failed');
            });
        return () => controller.abort();
    }, [url, sent]);

    return { table, loading: state === 'loading', failed: state === 'failed', visit: setQuery };
}

function ChoiceTable({
    table,
    loading,
    visit,
    choices,
    multiple,
    disabledOptions,
    onChoose,
}: {
    table: SelectTable;
    loading: boolean;
    visit: (params: ListParams) => void;
    choices: SelectOption[];
    multiple: boolean;
    disabledOptions: string[];
    onChoose: (options: SelectOption[], selected: boolean) => void;
}) {
    const { records, options, query } = table;
    // A click on a row chooses its record, where the list would open it.
    const resource = useMemo(
        () => ({
            ...table.resource,
            table: { ...table.resource.table, recordClick: 'select' as const, selectable: false },
        }),
        [table.resource],
    );
    // By the route key, which the table tells its rows by, and which isn't always the value that the select writes.
    const offered = useMemo(
        () => new Map(records.data.map((record, index) => [recordKey(table.resource, record), options[index]])),
        [table.resource, records, options],
    );
    const choosable = useMemo(
        () =>
            Object.fromEntries(
                [...offered].flatMap(([key, option]) => (disabledOptions.includes(option.value) ? [] : [[key, []]])),
            ),
        [offered, disabledOptions],
    );
    const selected = useMemo(
        () =>
            [...offered].flatMap(([key, option]) =>
                choices.some((choice) => choice.value === option.value) ? [key] : [],
            ),
        [offered, choices],
    );
    const embedded: EmbeddedTable = {
        namespace: 'select',
        prop: '',
        recordUrl: () => '',
        runnerFor: () => NO_RUNNER,
        url: '',
        runner: NO_RUNNER,
        source: { visit, loading },
        choosing: {
            multiple,
            held: {
                selected,
                onSelect: (keys, chosen) =>
                    onChoose(
                        keys.flatMap((key) => offered.get(key) ?? []),
                        chosen,
                    ),
            },
        },
    };
    return (
        <DataTable
            resource={resource}
            records={records}
            can={NO_ABILITIES}
            bulkActions={choosable}
            query={query}
            embedded={embedded}
        />
    );
}

const NO_ABILITIES = {};
// The table comes without its actions, so nothing runs.
const NO_RUNNER = { run: () => {}, running: null, modal: null };
