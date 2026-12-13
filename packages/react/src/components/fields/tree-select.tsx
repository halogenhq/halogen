import { afterWrites, errorId, type FieldProps, type SelectOption, type TreeSelect } from '@halogenhq/core';
import { http } from '@inertiajs/react';
import { Tree, TreeGroup, TreeItem, TreeItemIndicator, TreeItemLabel, type TreeItemData } from '@ui-sdk/react/tree';
import { ChevronDownIcon, ChevronRightIcon, XIcon } from 'lucide-react';
import { useEffect, useMemo, useState } from 'react';
import { controlState } from '@/components/fields/control-state';
import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
import { toKey } from '@/components/fields/select';
import { Button } from '@/components/ui/button';
import { Field, FieldDescription, FieldError } from '@/components/ui/field';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

/**
 * The props of a tree beside the field contract: the resource's URL, under which it loads its records, the label of
 * the record that it starts with, which the edit page preloads, and the route key of the record being edited, which a
 * tree that ignores it sends.
 */
type Props = FieldProps<TreeSelect> & {
    optionsUrl: string;
    optionLabel?: string;
    recordKey?: string;
};

/**
 * A choice of a related record among records that nest, such as a category's parent: a button that shows the chosen
 * record and opens the tree of the records, which it loads from the field-options endpoint as it mounts. Choosing a
 * record closes the tree; a nullable column clears the choice with the button beside it. A record whose parent the
 * options leave out, such as the record being edited, is left out with everything under it.
 */
export function TreeSelectField({
    component,
    value,
    onChange,
    onBlur,
    id,
    ariaDescribedBy,
    error,
    disabled,
    ...props
}: Props) {
    const { name, relationship, nullable, required, placeholder, expanded } = component;
    const t = useTranslator();
    const [open, setOpen] = useState(false);
    const options = useTreeOptions(
        `${props.optionsUrl}/fields/${encodeURIComponent(name)}/options`,
        relationship.ignoreRecord && props.recordKey !== undefined ? { record: props.recordKey } : {},
    );
    const items = useMemo(() => nest(options.items), [options.items]);
    const chosen = toKey(value);
    const label =
        chosen === null
            ? (placeholder ?? '—')
            : (options.items.find((option) => option.value === chosen)?.label ?? props.optionLabel ?? chosen);
    const clearable = nullable && !required && chosen !== null && !disabled;

    return (
        <Field data-invalid={!!error}>
            <FieldHeading component={component} id={id} />
            <div className="relative">
                <Popover open={open} onOpenChange={setOpen}>
                    <PopoverTrigger
                        render={
                            <Button
                                id={id}
                                type="button"
                                variant="outline"
                                disabled={disabled}
                                onBlur={onBlur}
                                aria-invalid={!!error}
                                aria-describedby={ariaDescribedBy}
                                className={cn(
                                    'w-full justify-between border-input bg-transparent font-normal aria-invalid:border-danger',
                                    controlState({ disabled }),
                                )}
                            />
                        }
                    >
                        {/* The clear button sits between the label and the chevron. */}
                        <span
                            className={cn('truncate', chosen === null && 'text-muted-foreground', clearable && 'pe-7')}
                        >
                            {label}
                        </span>
                        {!disabled && <ChevronDownIcon className="text-muted-foreground" />}
                    </PopoverTrigger>
                    <PopoverContent align="start" className="max-h-80 w-(--anchor-width) overflow-y-auto p-1">
                        {options.failed ? (
                            <p className="p-2 text-sm">{t('forms.fields.select.failed')}</p>
                        ) : items.length === 0 ? (
                            <p className="p-2 text-sm text-muted-foreground">
                                {options.loading ? t('forms.fields.select.searching') : t('forms.fields.select.empty')}
                            </p>
                        ) : (
                            <Tree
                                aria-label={component.label}
                                items={items}
                                value={chosen}
                                defaultExpanded={expanded ? branches(items) : ancestors(options.items, chosen)}
                                expandOnPress={false}
                                onValueChange={(next: string | null) => {
                                    onChange(next);
                                    setOpen(false);
                                }}
                            >
                                <Items items={items} />
                            </Tree>
                        )}
                    </PopoverContent>
                </Popover>
                {clearable && (
                    <Button
                        type="button"
                        variant="ghost"
                        size="icon-xs"
                        aria-label={t('actions.clear')}
                        className="absolute end-8 top-1/2 -translate-y-1/2 text-muted-foreground"
                        onClick={() => onChange(null)}
                    >
                        <XIcon />
                    </Button>
                )}
            </div>
            <FieldHelperText component={component} id={id} value={value} />
            {options.failed && <FieldDescription role="alert">{t('forms.fields.select.failed')}</FieldDescription>}
            <FieldError id={errorId(id)}>{error}</FieldError>
        </Field>
    );
}

/** The tree's rows, each branch with the indicator that expands it and its children's group. */
function Items({ items }: { items: TreeItemData[] }) {
    return items.map((item) => (
        <TreeItem key={item.value} value={item.value}>
            <TreeItemLabel className="flex items-center gap-1 rounded-md px-2 py-1.5 text-sm data-[selected]:bg-accent data-highlighted:bg-muted">
                {item.children ? (
                    <TreeItemIndicator className="text-muted-foreground data-expanded:rotate-90">
                        <ChevronRightIcon className="size-4 rtl:-scale-x-100" />
                    </TreeItemIndicator>
                ) : (
                    <span className="size-4 shrink-0" />
                )}
                {item.label}
            </TreeItemLabel>
            {item.children && (
                <TreeGroup className="ps-4">
                    <Items items={item.children} />
                </TreeGroup>
            )}
        </TreeItem>
    ));
}

/** The options as a tree: each under the option whose value is its `parent`, from those without one. */
export function nest(options: SelectOption[]): TreeItemData[] {
    const children = new Map<string | null, SelectOption[]>();
    for (const option of options) {
        const parent = option.parent ?? null;
        children.set(parent, [...(children.get(parent) ?? []), option]);
    }
    // Only what hangs from the root shows, so an option whose parent is missing leaves with its own children.
    const under = (parent: string | null): TreeItemData[] =>
        (children.get(parent) ?? []).map((option) => {
            const nested = under(option.value);
            return nested.length > 0
                ? { value: option.value, label: option.label, children: nested }
                : { value: option.value, label: option.label };
        });
    return under(null);
}

/** The values of every branch of the tree. */
function branches(items: TreeItemData[]): string[] {
    return items.flatMap((item) => (item.children ? [item.value, ...branches(item.children)] : []));
}

/** The values of the options above `value`, which start expanded so that the chosen one shows. */
function ancestors(options: SelectOption[], value: string | null): string[] {
    const parents = new Map(options.map((option) => [option.value, option.parent ?? null]));
    const above: string[] = [];
    let parent = value === null ? null : (parents.get(value) ?? null);
    while (parent !== null && !above.includes(parent)) {
        above.push(parent);
        parent = parents.get(parent) ?? null;
    }
    return above;
}

/**
 * Every option of the tree, which it loads from `url` once, with `params`, once no save is in flight (see
 * `afterWrites`).
 */
function useTreeOptions(url: string, params: Record<string, string>) {
    const [state, setState] = useState<{ items: SelectOption[]; loading: boolean; failed: boolean }>({
        items: [],
        loading: true,
        failed: false,
    });
    const query = JSON.stringify(params);
    useEffect(() => {
        const controller = new AbortController();
        afterWrites()
            // Inertia's client, which sends the XSRF token and runs the app's request handlers.
            .then(() =>
                http.getClient().request({
                    method: 'get',
                    url,
                    params: JSON.parse(query) as Record<string, string>,
                    headers: { Accept: 'application/json' },
                    signal: controller.signal,
                }),
            )
            .then((response) => {
                const items: unknown = JSON.parse(response.data);
                if (!Array.isArray(items)) throw new TypeError('The options are not a list.');
                setState({ items: items as SelectOption[], loading: false, failed: false });
            })
            .catch(() => !controller.signal.aborted && setState({ items: [], loading: false, failed: true }));
        return () => controller.abort();
    }, [url, query]);
    return state;
}
