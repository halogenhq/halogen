import { afterWrites, type SelectOption, type SelectOptionPaginator } from '@halogenhq/core';
import { http } from '@inertiajs/react';
import { useAsyncOptions } from '@ui-sdk/react/async-options';
import { PencilIcon, PlusIcon } from 'lucide-react';
import { lazy, useState, type ReactNode } from 'react';
import { Suspense } from '@/components/suspense';
import type { ListProps, SingleProps } from '@/components/fields/select';
import { Chips, labelOf, Options, SearchInput } from '@/components/fields/select-parts';
import { Button } from '@/components/ui/button';
import { Combobox, useComboboxAnchor } from '@/components/ui/combobox';
import { useListAnnouncement } from '@/hooks/use-list-announcement';
import { useTranslator } from '@/lib/i18n';

const OptionFormDialog = lazy(() =>
    import('@/components/fields/option-form').then((module) => ({ default: module.OptionFormDialog })),
);

/**
 * What a relationship select searches: its field-options endpoint, whether it loads as it shows, what it sends, how
 * long the typing pauses before a search, and the option forms that the user may open.
 */
export type Related = {
    url: string;
    preload: boolean;
    params: Record<string, string>;
    debounce?: number;
    optionForm: OptionFormTarget;
};

/** The option forms of a relationship select: their endpoint, which of them the user may open, and the field's label. */
type OptionFormTarget = { url: string; create: boolean; edit: boolean; label: string };

/**
 * A combobox over a related model's records, searched on the server as the user types. It starts with
 * the chosen record, labelled by the preloaded label, and loads the first records when it opens.
 */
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
    const t = useTranslator();
    const announcement = useListAnnouncement();
    const isDisabled = (key: string) => choice.disabledOptions.includes(key);

    return (
        <OptionForms
            target={search.optionForm}
            chosen={value}
            onSaved={(option) => {
                setKnown([option]);
                onChange(option.value);
            }}
        >
            <Combobox
                {...related.props}
                announcement={announcement}
                itemToLabel={(key) => labelOf([...known, ...related.options], key)}
                name={choice.name}
                required={choice.required}
                disabled={choice.disabled}
                value={value}
                onValueChange={(key) => {
                    const option = related.options.find((option) => option.value === key);
                    if (option) setKnown([option]);
                    onChange(key);
                }}
            >
                <SearchInput
                    choice={choice}
                    placeholder={choice.placeholder ?? choice.messages.searchPrompt ?? t('forms.fields.select.search')}
                />
                <Options
                    choice={choice}
                    options={related.options}
                    isDisabled={isDisabled}
                    failed={related.failed}
                    searched={related.searched}
                    total={related.total}
                />
            </Combobox>
        </OptionForms>
    );
}

/**
 * The chips of the records of a related model that a `belongs_to_many` select links, over a combobox that searches
 * them on the server as the user types. The chips start labelled by the preloaded labels.
 */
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
    const t = useTranslator();
    const announcement = useListAnnouncement();
    const anchor = useComboboxAnchor();
    const isDisabled = (key: string) => choice.disabledOptions.includes(key);
    const label = (key: string) => labelOf([...known, ...related.options], key);

    return (
        <OptionForms
            target={{ ...search.optionForm, edit: false }}
            chosen={null}
            onSaved={(option) => {
                setKnown((known) => [...known.filter((other) => other.value !== option.value), option]);
                if (!value.includes(option.value)) onChange([...value, option.value]);
            }}
        >
            <Combobox
                {...related.props}
                multiple
                announcement={announcement}
                itemToLabel={label}
                maxSelected={choice.maxItems ?? undefined}
                name={choice.name}
                required={choice.required}
                disabled={choice.disabled}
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
                    placeholder={choice.placeholder ?? choice.messages.searchPrompt ?? t('forms.fields.select.search')}
                />
                <Options
                    choice={choice}
                    options={related.options}
                    isDisabled={isDisabled}
                    anchor={anchor}
                    failed={related.failed}
                    searched={related.searched}
                    total={related.total}
                />
            </Combobox>
        </OptionForms>
    );
}

/**
 * The options of a relationship's combobox, through UI SDK's async options: `initial` until it first opens, or with
 * `preload` until it shows, which loads the first records from its options endpoint, a field's or a select column's,
 * and then the records that the typed search finds, each once no save is in flight (see `afterWrites`). The server
 * filters them, so the combobox keeps every one it gets. The endpoint sends them a page at a time with their total,
 * and the next page loads as the list reaches its last option; a page's own form, whose endpoint sends one list, loads
 * no more.
 */
export function useRelatedSearch(
    { url, preload, params, debounce }: Pick<Related, 'url' | 'preload' | 'params' | 'debounce'>,
    initial: SelectOption[],
) {
    const [opened, setOpened] = useState(preload);
    const [searched, setSearched] = useState(false);
    const [total, setTotal] = useState<number>();
    const async = useAsyncOptions<SelectOption>(
        async (search, { signal, page }) => {
            await afterWrites();
            // Inertia's client, which sends the XSRF token and runs the app's request handlers.
            const response = await http.getClient().request({
                method: 'get',
                url,
                params: { ...params, ...(search === '' ? {} : { search }), page: page + 1 },
                headers: { Accept: 'application/json' },
                signal,
            });
            const found = JSON.parse(response.data) as SelectOption[] | SelectOptionPaginator;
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
        searched,
        total: opened ? total : undefined,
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
                if (details.reason === 'input-change' || details.reason === 'clear-press') {
                    setSearched(search !== '');
                    async.setQuery(search, details);
                }
            },
        },
    };
}

/**
 * A relationship select with the buttons of the option forms that the user may open beside it: one that creates a
 * related record, and one that edits the `chosen` one. Each opens its modal, which loads the related resource's form,
 * and `onSaved` receives the option of the record that it saved.
 */
function OptionForms({
    target,
    chosen,
    onSaved,
    children,
}: {
    target: OptionFormTarget;
    chosen: string | null;
    onSaved: (option: SelectOption) => void;
    children: ReactNode;
}) {
    const t = useTranslator();
    const [open, setOpen] = useState<{ url: string; title: string } | null>(null);
    const edit = target.edit && chosen !== null;
    if (!target.create && !edit) return children;
    const create = t('forms.fields.select.create_option', { label: target.label });
    const change = t('forms.fields.select.edit_option', { label: target.label });

    return (
        <div className="flex items-start gap-2">
            <div className="min-w-0 flex-1">{children}</div>
            {edit && (
                <Button
                    type="button"
                    variant="outline"
                    size="icon"
                    aria-label={change}
                    onClick={() => setOpen({ url: `${target.url}/${encodeURIComponent(chosen)}`, title: change })}
                >
                    <PencilIcon />
                </Button>
            )}
            {target.create && (
                <Button
                    type="button"
                    variant="outline"
                    size="icon"
                    aria-label={create}
                    onClick={() => setOpen({ url: target.url, title: create })}
                >
                    <PlusIcon />
                </Button>
            )}
            {open && (
                <Suspense>
                    <OptionFormDialog
                        url={open.url}
                        title={open.title}
                        onSaved={onSaved}
                        onClosed={() => setOpen(null)}
                    />
                </Suspense>
            )}
        </div>
    );
}
