import type { SelectOption, SelectOptionPaginator } from '@halogenhq/core';
import { useAsyncOptions } from '@ui-sdk/react/async-options';
import { ComboboxCreate } from '@ui-sdk/react/combobox';
import { PencilIcon, PlusIcon, TableIcon } from 'lucide-react';
import { useState, type ComponentProps } from 'react';
import { Suspense } from '@/components/suspense';
import type { ListProps, SingleProps } from '@/components/fields/select';
import { Chips, labelOf, Options, SearchInput, useSelectedLabel } from '@/components/fields/select-parts';
import { Combobox, useComboboxAnchor } from '@/components/ui/combobox';
import { InputGroupButton } from '@/components/ui/input-group';
import { useListAnnouncement } from '@/hooks/use-list-announcement';
import { getJson } from '@/lib/http';
import { useTranslator } from '@/lib/i18n';
import { lazyExport } from '@/lib/lazy';

const OptionFormDialog = lazyExport(() => import('@/components/fields/option-form'), 'OptionFormDialog');
const TableSelectDialog = lazyExport(() => import('@/components/fields/table-select'), 'TableSelectDialog');

export type Related = {
    url: string;
    preload: boolean;
    params: Record<string, string | string[]>;
    debounce?: number;
    optionForm: OptionFormTarget;
    table: TableTarget;
};

// `titleAttribute` is the related model's column that labels its records, which a created record takes from the search.
// `query` follows each of the modal's URLs, as the type of a polymorphic relation's record select.
type OptionFormTarget = {
    url: string;
    query: string;
    create: boolean;
    edit: boolean;
    label: string;
    titleAttribute?: string;
};

type TableTarget = { url: string; show: boolean; label: string };

// A combobox over a related model's records, searched on the server as the user types. It starts with the chosen
// record, labelled by the preloaded label, and loads the first records when it opens.
export function RelationshipSingle({
    choice,
    value,
    onChange,
    label,
    related: search,
}: SingleProps & { label?: string; related: Related }) {
    // The chosen record keeps its label while the options show the results of another search.
    const [known, setKnown] = useState<SelectOption[]>(() =>
        value === null ? [] : [{ value, label: label ?? value }],
    );
    const related = useRelatedSearch(search, known);
    const announcement = useListAnnouncement();
    const anchor = useComboboxAnchor();
    const selected = useSelectedLabel();
    const isDisabled = (key: string) => choice.disabledOptions.includes(key);
    const forms = useOptionForms(search.optionForm, (option) => {
        setKnown([option]);
        onChange(option.value);
    });
    const table = useTableSelect(search, {
        chosen: value === null ? [] : [optionOf([...known, ...related.options], value)],
        multiple: false,
        maxItems: null,
        disabledOptions: choice.disabledOptions,
        onChosen: (options) => {
            setKnown(options);
            onChange(options[0]?.value ?? null);
        },
    });

    return (
        <>
            <Combobox
                {...related.props}
                onOpenChange={(open, details) => {
                    related.props.onOpenChange(open);
                    selected.onOpenChange(open, details);
                }}
                onOpenChangeComplete={selected.onOpenChangeComplete}
                announcement={announcement}
                autoHighlight={!!forms.create}
                itemToLabel={(key) => labelOf([...known, ...related.options], key)}
                name={choice.name}
                required={choice.required}
                disabled={choice.disabled}
                readOnly={choice.readOnly}
                value={value}
                onValueChange={(key) => {
                    const option = related.options.find((option) => option.value === key);
                    if (option) setKnown([option]);
                    onChange(key);
                }}
            >
                <SearchInput
                    ref={selected.input}
                    anchor={anchor}
                    choice={choice}
                    placeholder={choice.placeholder}
                    actions={
                        <>
                            {value !== null && forms.editButton(value)}
                            {table.button}
                        </>
                    }
                />
                <Options
                    choice={choice}
                    options={related.options}
                    isDisabled={isDisabled}
                    anchor={anchor}
                    failed={related.failed}
                    total={related.total}
                    create={forms.create}
                />
            </Combobox>
            {forms.dialog}
            {table.dialog}
        </>
    );
}

// The chips of the records that a many-to-many select links, over a combobox that searches them on the server.
export function RelationshipMultiple({
    choice,
    value,
    onChange,
    labels,
    related: search,
}: ListProps & { labels: SelectOption[]; related: Related }) {
    // The chosen records keep their labels while the options show the results of another search.
    const [known, setKnown] = useState(labels);
    const related = useRelatedSearch(search, []);
    const announcement = useListAnnouncement();
    const anchor = useComboboxAnchor();
    const isDisabled = (key: string) => choice.disabledOptions.includes(key);
    const label = (key: string) => labelOf([...known, ...related.options], key);
    const create = search.optionForm.create && (choice.maxItems === null || value.length < choice.maxItems);
    const forms = useOptionForms({ ...search.optionForm, create, edit: false }, (option) => {
        setKnown((known) => [...known.filter((other) => other.value !== option.value), option]);
        if (!value.includes(option.value)) onChange([...value, option.value]);
    });
    const table = useTableSelect(search, {
        chosen: value.map((key) => optionOf([...known, ...related.options], key)),
        multiple: true,
        maxItems: choice.maxItems,
        disabledOptions: choice.disabledOptions,
        onChosen: (options) => {
            setKnown(options);
            onChange(options.map((option) => option.value));
        },
    });

    return (
        <>
            <Combobox
                {...related.props}
                multiple
                announcement={announcement}
                autoHighlight={!!forms.create}
                itemToLabel={label}
                maxSelected={choice.maxItems ?? undefined}
                name={choice.name}
                required={choice.required}
                disabled={choice.disabled}
                readOnly={choice.readOnly}
                value={value}
                onValueChange={(keys) => {
                    const added = related.options.filter(
                        (option) => keys.includes(option.value) && !known.some((other) => other.value === option.value),
                    );
                    if (added.length > 0) setKnown((known) => [...known, ...added]);
                    onChange(keys);
                }}
            >
                <Chips
                    choice={choice}
                    anchor={anchor}
                    label={label}
                    placeholder={choice.placeholder}
                    actions={table.button}
                    onReorder={choice.reorderable ? onChange : undefined}
                />
                <Options
                    choice={choice}
                    options={related.options}
                    isDisabled={isDisabled}
                    anchor={anchor}
                    failed={related.failed}
                    total={related.total}
                    create={forms.create}
                />
            </Combobox>
            {forms.dialog}
            {table.dialog}
        </>
    );
}

// The server filters the records, so the combobox keeps every one it gets. Its first load waits until it opens, or with
// `preload` until it shows. The endpoint sends a page at a time with the total, and the next page loads as the list
// reaches its last option. One that sends a plain list has no more.
export function useRelatedSearch(
    { url, preload, params, debounce }: Pick<Related, 'url' | 'preload' | 'params' | 'debounce'>,
    initial: SelectOption[],
) {
    const [opened, setOpened] = useState(preload);
    const [total, setTotal] = useState<number>();
    const async = useAsyncOptions<SelectOption>(
        async (search, { signal, page }) => {
            const found = await getJson<SelectOption[] | SelectOptionPaginator>(url, {
                params: { ...params, ...(search === '' ? {} : { search }), page: page + 1 },
                signal,
            });
            if (Array.isArray(found)) {
                setTotal(undefined);
                return found;
            }
            setTotal(found.total);
            return { items: found.data, hasMore: found.current_page < found.last_page };
        },
        { immediate: preload, debounce },
    );
    const options = opened ? async.items : initial;

    return {
        options,
        failed: async.status === 'error',
        total: opened ? total : undefined,
        search: async.setQuery,
        props: {
            items: options,
            filter: false as const,
            status: async.status,
            onLoadMore: async.loadMore,
            onOpenChange: (open: boolean) => {
                if (!open || opened) return;
                setOpened(true);
                async.reload();
            },
            onQueryChange: (search: string, details: { reason: string; composing?: boolean }) => {
                if (details.reason === 'input-change' || details.reason === 'clear-press')
                    async.setQuery(search, details);
            },
        },
    };
}

// The option forms of a relationship select: the list's last option creates a related record named as the user typed,
// and a button inside the field edits the chosen one. Each opens its modal, which loads the related resource's form,
// and `onSaved` receives the option of the record that it saved.
function useOptionForms(target: OptionFormTarget, onSaved: (option: SelectOption) => void) {
    const t = useTranslator();
    const [open, setOpen] = useState<{ url: string; title: string; draft?: Record<string, string> } | null>(null);
    const created = t('forms.fields.select.create_option', { label: target.label });
    const change = t('forms.fields.select.edit_option', { label: target.label });

    return {
        create: target.create && (
            <ComboboxCreate
                onCreate={(query) =>
                    setOpen({
                        url: `${target.url}${target.query}`,
                        title: created,
                        draft: target.titleAttribute ? { [target.titleAttribute]: query } : undefined,
                    })
                }
                className="relative flex w-full cursor-default items-center gap-2 rounded-md py-1 pe-8 ps-1.5 text-sm outline-hidden select-none data-highlighted:bg-accent data-highlighted:text-accent-foreground [&_svg]:pointer-events-none [&_svg]:size-4 [&_svg]:shrink-0"
            >
                {(state) => (
                    <>
                        <PlusIcon aria-hidden="true" />
                        <span className="truncate">
                            {t('forms.fields.select.create_option_named', { query: state.query })}
                        </span>
                    </>
                )}
            </ComboboxCreate>
        ),
        editButton: (chosen: string) =>
            target.edit && (
                <InputGroupButton
                    size="icon-xs"
                    variant="ghost"
                    aria-label={change}
                    onClick={() =>
                        setOpen({ url: `${target.url}/${encodeURIComponent(chosen)}${target.query}`, title: change })
                    }
                >
                    <PencilIcon />
                </InputGroupButton>
            ),
        dialog: open && (
            <Suspense>
                <OptionFormDialog
                    url={open.url}
                    title={open.title}
                    draft={open.draft}
                    onSaved={onSaved}
                    onClosed={() => setOpen(null)}
                />
            </Suspense>
        ),
    };
}

// The button of a select that chooses from a table too, and the modal that it opens.
function useTableSelect(
    { table, params }: Pick<Related, 'table' | 'params'>,
    modal: Omit<ComponentProps<typeof TableSelectDialog>, 'url' | 'params' | 'title' | 'onClosed'>,
) {
    const t = useTranslator();
    const [open, setOpen] = useState(false);
    const title = t('forms.fields.select.table_open', { label: table.label });

    return {
        button: table.show && (
            <InputGroupButton size="icon-xs" variant="ghost" aria-label={title} onClick={() => setOpen(true)}>
                <TableIcon />
            </InputGroupButton>
        ),
        dialog: open && (
            <Suspense>
                <TableSelectDialog
                    {...modal}
                    url={table.url}
                    params={params}
                    title={title}
                    onClosed={() => setOpen(false)}
                />
            </Suspense>
        ),
    };
}

// Labelled by its key when none of them has it.
function optionOf(options: SelectOption[], key: string): SelectOption {
    return options.find((option) => option.value === key) ?? { value: key, label: key };
}
