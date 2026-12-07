import {
    derivedValues,
    errorId,
    followers,
    initialValues,
    resolveForm,
    shownFields,
    type AnyComponent,
    type FieldProps,
    type FormStore,
    type Repeater,
    type Translator,
} from '@halogenhq/core';
import type { FormDataConvertible } from '@inertiajs/core';
import { cn } from 'cn';
import { ArrowDownIcon, ArrowUpIcon, ChevronDownIcon, CopyIcon, PlusIcon, Trash2Icon } from 'lucide-react';
import { useEffect, useId, useRef, useState, type ReactNode } from 'react';
import { flushSync } from 'react-dom';
import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
import { Button } from '@/components/ui/button';
import { Collapsible, CollapsibleContent, CollapsibleTrigger } from '@/components/ui/collapsible';
import { FieldError, FieldSet } from '@/components/ui/field';
import { useTranslator } from '@/lib/i18n';

export type Item = Record<string, FormDataConvertible>;

type Props = FieldProps<Repeater> & {
    /** The form's store, which each item's store narrows to the item. */
    store: FormStore;
    /**
     * Renders an item's components over its store, their controls' ids starting with `idPrefix`, beside `siblings`,
     * the other items.
     */
    renderItem: (store: FormStore, idPrefix: string, siblings: Item[]) => ReactNode;
};

/**
 * A card per item of the list, each laying out the repeater's components over the item's values, with buttons that
 * move, clone, delete and collapse it, and a button that adds an item of the components' defaults. An item's fields
 * evaluate their conditions over the item, and show the server's errors under their path, such as `members.1.name`.
 * A collapsed item keeps its fields mounted, and expands when one of them has an error or fails the browser's
 * validation.
 */
export function RepeaterField(props: Props) {
    const { component, value, onChange, id, error, disabled, store, renderItem } = props;
    const { label, maxItems, itemLabel, addActionLabel } = component;
    const t = useTranslator();
    const items = Array.isArray(value) ? (value as Item[]) : [];
    const [keys, setKeys, initial] = useItemKeys(items.length);
    const full = maxItems != null && items.length >= maxItems;
    const can = {
        add: !disabled && component.addable !== false && !full,
        delete: !disabled && component.deletable !== false,
        reorder: !disabled && component.reorderable !== false,
        clone: !disabled && !!component.cloneable && !full,
    };

    const write = (next: Item[], nextKeys: string[]) => {
        setKeys(nextKeys);
        onChange(next);
    };
    const blank = () => initialValues(shownFields(component.children, store.operation)) as Item;
    const move = (index: number, to: number) => write(swap(items, index, to), swap(keys, index, to));

    return (
        <FieldSet data-invalid={!!error}>
            <FieldHeading component={component} id={id} legendId={`${id}-legend`} />
            <div role="group" aria-labelledby={`${id}-legend`} className="grid gap-3">
                {items.map((item, index) => {
                    const path = `${component.name}.${index}`;
                    const heading = itemHeading(t, item, itemLabel, index);
                    const invalid = Object.keys(store.errors).some((key) => key === path || key.startsWith(`${path}.`));
                    return (
                        <RepeaterItem
                            key={keys[index]}
                            heading={heading}
                            collapsible={!!component.collapsible}
                            collapsed={!!component.collapsed && initial.has(keys[index])}
                            invalid={invalid}
                            error={store.errors[path]}
                            errorId={errorId(`${id}.${index}`)}
                            actions={
                                <>
                                    {can.reorder && (
                                        <>
                                            <ItemButton
                                                label={t('forms.fields.repeater.move_up', { label: heading })}
                                                disabled={index === 0}
                                                onClick={() => move(index, index - 1)}
                                            >
                                                <ArrowUpIcon />
                                            </ItemButton>
                                            <ItemButton
                                                label={t('forms.fields.repeater.move_down', { label: heading })}
                                                disabled={index === items.length - 1}
                                                onClick={() => move(index, index + 1)}
                                            >
                                                <ArrowDownIcon />
                                            </ItemButton>
                                        </>
                                    )}
                                    {can.clone && (
                                        <ItemButton
                                            label={t('forms.fields.repeater.clone', { label: heading })}
                                            onClick={() =>
                                                write(
                                                    insert(items, index + 1, structuredClone(item)),
                                                    insert(keys, index + 1, newKey()),
                                                )
                                            }
                                        >
                                            <CopyIcon />
                                        </ItemButton>
                                    )}
                                    {can.delete && (
                                        <ItemButton
                                            label={t('forms.fields.repeater.delete', { label: heading })}
                                            onClick={() => write(remove(items, index), remove(keys, index))}
                                        >
                                            <Trash2Icon />
                                        </ItemButton>
                                    )}
                                </>
                            }
                        >
                            {renderItem(
                                itemStore(store, component.children, path, item, disabled, t, (next) =>
                                    onChange(items.map((other, at) => (at === index ? next : other))),
                                ),
                                `${id}.${index}.`,
                                remove(items, index),
                            )}
                        </RepeaterItem>
                    );
                })}
                {can.add && (
                    <Button
                        type="button"
                        variant="outline"
                        size="sm"
                        className="w-fit"
                        id={items.length === 0 ? id : undefined}
                        onClick={() => write([...items, blank()], [...keys, newKey()])}
                    >
                        <PlusIcon aria-hidden="true" data-icon="inline-start" />
                        {addActionLabel ?? t('forms.fields.repeater.add', { label })}
                    </Button>
                )}
            </div>
            <FieldHelperText component={component} id={id} value={value} />
            <FieldError id={errorId(id)}>{error}</FieldError>
        </FieldSet>
    );
}

type ItemProps = {
    heading: string;
    /** What the heading starts with, such as a block's icon. */
    icon?: ReactNode;
    collapsible: boolean;
    /** Whether the item starts collapsed. */
    collapsed: boolean;
    /** Whether one of the item's fields has an error, which expands it. */
    invalid: boolean;
    /** The error of the item itself, such as one that isn't an object. */
    error?: string;
    errorId: string;
    actions: ReactNode;
    children: ReactNode;
};

export function RepeaterItem({
    heading,
    icon,
    collapsible,
    collapsed,
    invalid,
    error,
    errorId,
    actions,
    children,
}: ItemProps) {
    const [open, setOpen] = useState(!collapsed || invalid);
    const [wasInvalid, setWasInvalid] = useState(invalid);
    const root = useRef<HTMLDivElement>(null);
    const headingId = useId();

    if (invalid !== wasInvalid) {
        setWasInvalid(invalid);
        if (invalid) setOpen(true);
    }

    useEffect(() => {
        const element = root.current;
        if (!element || !collapsible) return;
        // `invalid` doesn't bubble, so it is caught on the way down. Expanding at once lets the browser focus the
        // control it reports.
        const expand = () => flushSync(() => setOpen(true));
        element.addEventListener('invalid', expand, true);
        return () => element.removeEventListener('invalid', expand, true);
    }, [collapsible]);

    const expanded = open || !collapsible;
    return (
        <Collapsible
            ref={root}
            open={expanded}
            onOpenChange={setOpen}
            role="group"
            aria-labelledby={headingId}
            data-invalid={invalid || undefined}
            className="rounded-lg border bg-card text-card-foreground data-invalid:border-destructive"
        >
            <div className="flex items-center gap-1 py-1.5 ps-3 pe-1.5">
                {icon}
                <span id={headingId} className="min-w-0 flex-1 truncate text-sm font-medium">
                    {heading}
                </span>
                {actions}
                {collapsible && (
                    <CollapsibleTrigger
                        render={<Button type="button" variant="ghost" size="icon-sm" aria-label={heading} />}
                    >
                        <ChevronDownIcon
                            aria-hidden="true"
                            className={cn('transition-transform', expanded && 'rotate-180')}
                        />
                    </CollapsibleTrigger>
                )}
            </div>
            <CollapsibleContent keepMounted>
                <div className="grid gap-2 border-t p-3">
                    {children}
                    {error && <FieldError id={errorId}>{error}</FieldError>}
                </div>
            </CollapsibleContent>
        </Collapsible>
    );
}

export function ItemButton({
    label,
    disabled,
    onClick,
    children,
}: {
    label: string;
    disabled?: boolean;
    onClick: () => void;
    children: ReactNode;
}) {
    return (
        <Button
            type="button"
            variant="ghost"
            size="icon-sm"
            aria-label={label}
            title={label}
            disabled={disabled}
            onClick={onClick}
        >
            {children}
        </Button>
    );
}

/**
 * The store of the item at `path`, such as `members.0`, whose `children` fill it: its values, which its entries show
 * as its record, what its fields' conditions make of them, and the errors under its path. Its fields `write` the item
 * back into the list, with the values of the fields that derive theirs from the one written and still follow it, as
 * those whose value is the one they would derive. A disabled list disables them all. A wizard among the children
 * validates its steps' fields under their paths, such as `members.0.name`.
 */
export function itemStore(
    store: FormStore,
    children: AnyComponent[],
    path: string,
    item: Item,
    disabled: boolean,
    t: Translator,
    write: (item: Item) => void,
): FormStore {
    const fields = shownFields(children, store.operation);
    const { states, unsettled, values } = resolveForm(fields, item, store.operation);
    const prefix = `${path}.`;
    const errors = Object.fromEntries(
        Object.entries(store.errors).flatMap(([key, message]) =>
            key.startsWith(prefix) ? [[key.slice(prefix.length), message]] : [],
        ),
    );
    const validate = store.validate;
    return {
        ...store,
        components: children,
        record: item,
        fields,
        values: item,
        states: disabled ? new Map([...states].map(([name, state]) => [name, { ...state, disabled: true }])) : states,
        submitted: values,
        errors: { ...Object.fromEntries(unsettled.map((name) => [name, t('forms.unsettled')])), ...errors },
        setValue: (name, value) =>
            write({
                ...item,
                ...derivedValues(fields, followers(fields, item), name, { ...item, [name]: value }),
                [name]: value,
            }),
        validate:
            validate &&
            ((only, onValid) =>
                validate(
                    only.map((name) => prefix + name),
                    onValid,
                )),
    };
}

/** The item's `itemLabel` value, or its position. */
function itemHeading(t: Translator, item: Item, itemLabel: string | null | undefined, index: number) {
    const value = itemLabel ? item[itemLabel] : undefined;
    return (typeof value === 'string' && value.trim() !== '') || typeof value === 'number'
        ? String(value)
        : t('forms.fields.repeater.item', { position: index + 1 });
}

let lastKey = 0;

export function newKey() {
    lastKey += 1;
    return `item-${lastKey}`;
}

/**
 * A key per item, which follows it as items move, and the keys of the items the field started with. A list that
 * changes length without the field, such as a reset one, takes new keys.
 */
export function useItemKeys(count: number) {
    const [keys, setKeys] = useState(() => Array.from({ length: count }, newKey));
    const [initial] = useState(() => new Set(keys));
    if (keys.length !== count) {
        const fresh = Array.from({ length: count }, newKey);
        setKeys(fresh);
        return [fresh, setKeys, initial] as const;
    }
    return [keys, setKeys, initial] as const;
}

export function swap<T>(list: T[], index: number, to: number) {
    const next = [...list];
    [next[index], next[to]] = [next[to], next[index]];
    return next;
}

export function insert<T>(list: T[], index: number, value: T) {
    return [...list.slice(0, index), value, ...list.slice(index)];
}

export function remove<T>(list: T[], index: number) {
    return list.filter((_, at) => at !== index);
}
