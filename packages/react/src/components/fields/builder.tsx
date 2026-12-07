import {
    errorId,
    initialValues,
    MAX_WIDTHS,
    shownFields,
    type Builder,
    type BuilderBlock,
    type FieldProps,
    type FormStore,
} from '@halogenhq/core';
import type { FormDataConvertible } from '@inertiajs/core';
import { cn } from 'cn';
import { ArrowDownIcon, ArrowUpIcon, CopyIcon, PencilIcon, PlusIcon, Trash2Icon } from 'lucide-react';
import { useState, type ReactNode } from 'react';
import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
import { choiceLayout, gridColumns } from '@/components/fields/grid';
import {
    insert,
    ItemButton,
    itemStore,
    newKey,
    remove,
    RepeaterItem,
    swap,
    useItemKeys,
    type Item,
} from '@/components/fields/repeater';
import { Icon } from '@/components/icon';
import { Button } from '@/components/ui/button';
import { Command, CommandEmpty, CommandGroup, CommandInput, CommandItem, CommandList } from '@/components/ui/command';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuGroup,
    DropdownMenuItem,
    DropdownMenuLabel,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { FieldError, FieldSet } from '@/components/ui/field';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import { useTranslator } from '@/lib/i18n';

/** A block of the list: its type's name, and the values of that type's fields. */
type Block = { type?: FormDataConvertible; data?: FormDataConvertible };

type Props = FieldProps<Builder> & {
    /** The form's store, which each block's store narrows to the block's `data`. */
    store: FormStore;
    /**
     * Renders the components of a block of the type `block` over its store, their controls' ids starting with
     * `idPrefix`, beside `siblings`, the `data` of the list's other blocks of that type.
     */
    renderBlock: (block: BuilderBlock, store: FormStore, idPrefix: string, siblings: Item[]) => ReactNode;
};

/**
 * A card per block of the list, each laying out the components of its type over the block's `data`, with the
 * repeater's buttons that move, clone, delete and collapse it, and a picker of the types of block to add, or a button
 * when there is one type. The picker shows each type's icon, under its group's heading, in the builder's
 * `blockPickerColumns` and up to its `blockPickerWidth`, filters them as the user types when `searchable`, and no
 * longer offers a type once the list holds its `maxItems`. A block's heading is its type's label and, unless
 * `blockNumbers` is off, its position, after its type's icon with `blockIcons`. With `blockPreviews`, a block shows its
 * values as a View page would until the user edits it. A block's fields evaluate their conditions over its `data`, and
 * show the server's errors under its path, such as `content.1.data.title`. A block of a type that the builder doesn't
 * declare shows no fields.
 */
export function BuilderField(props: Props) {
    const { component, value, onChange, id, error, disabled, store, renderBlock } = props;
    const { label, maxItems, addActionLabel, blocks } = component;
    const t = useTranslator();
    const items = Array.isArray(value) ? (value as Block[]) : [];
    const [keys, setKeys, initial] = useItemKeys(items.length);
    const [editing, setEditing] = useState<ReadonlySet<string>>(new Set());
    const full = maxItems != null && items.length >= maxItems;
    const count = (block: BuilderBlock) => items.filter((item) => item.type === block.name).length;
    const offered = (block: BuilderBlock) => block.maxItems == null || count(block) < block.maxItems;
    const can = {
        add: !disabled && component.addable !== false && !full && blocks.some(offered),
        delete: !disabled && component.deletable !== false,
        reorder: !disabled && component.reorderable !== false,
        clone: !disabled && !!component.cloneable && !full,
    };

    const write = (next: Block[], nextKeys: string[]) => {
        setKeys(nextKeys);
        onChange(next as FormDataConvertible);
    };
    const add = (block: BuilderBlock) => {
        const key = newKey();
        setEditing((keys) => new Set([...keys, key]));
        write(
            [...items, { type: block.name, data: initialValues(shownFields(block.children, store.operation)) }],
            [...keys, key],
        );
    };
    const move = (index: number, to: number) => write(swap(items, index, to), swap(keys, index, to));
    const addLabel = addActionLabel ?? t('forms.fields.repeater.add', { label });

    return (
        <FieldSet data-invalid={!!error}>
            <FieldHeading component={component} id={id} legendId={`${id}-legend`} />
            <div role="group" aria-labelledby={`${id}-legend`} className="grid gap-3">
                {items.map((item, index) => {
                    const path = `${component.name}.${index}`;
                    const block = blocks.find(({ name }) => name === item.type);
                    const name = block?.label ?? String(item.type ?? '');
                    const heading =
                        component.blockNumbers === false
                            ? name
                            : t('forms.fields.builder.item', { label: name, position: index + 1 });
                    const data = isItem(item.data) ? item.data : {};
                    const invalid = Object.keys(store.errors).some((key) => key === path || key.startsWith(`${path}.`));
                    // A block that fails validation shows its form, where its errors are.
                    const previewing = !!component.blockPreviews && !editing.has(keys[index]) && !invalid;
                    const siblings = items.flatMap((other, at) =>
                        at !== index && other.type === item.type && isItem(other.data) ? [other.data] : [],
                    );
                    const blockStore =
                        block &&
                        itemStore(store, block.children, `${path}.data`, data, disabled, t, (next) =>
                            onChange(
                                items.map((other, at) =>
                                    at === index ? { ...item, data: next } : other,
                                ) as FormDataConvertible,
                            ),
                        );
                    return (
                        <RepeaterItem
                            key={keys[index]}
                            heading={heading}
                            icon={
                                component.blockIcons && block?.icon ? (
                                    <Icon
                                        name={block.icon}
                                        aria-hidden="true"
                                        className="size-4 text-muted-foreground"
                                    />
                                ) : undefined
                            }
                            collapsible={!!component.collapsible}
                            collapsed={!!component.collapsed && initial.has(keys[index])}
                            invalid={invalid}
                            error={store.errors[path]}
                            errorId={errorId(`${id}.${index}`)}
                            actions={
                                <>
                                    {previewing && block && !disabled && (
                                        <ItemButton
                                            label={t('forms.fields.builder.edit', { label: heading })}
                                            onClick={() => setEditing((all) => new Set([...all, keys[index]]))}
                                        >
                                            <PencilIcon />
                                        </ItemButton>
                                    )}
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
                                    {can.clone && block && offered(block) && (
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
                            {block &&
                                blockStore &&
                                renderBlock(
                                    block,
                                    previewing ? { ...blockStore, operation: 'view' } : blockStore,
                                    `${id}.${index}.data.`,
                                    siblings,
                                )}
                        </RepeaterItem>
                    );
                })}
                {can.add &&
                    (blocks.length === 1 ? (
                        <Button
                            type="button"
                            variant="outline"
                            size="sm"
                            className="w-fit"
                            id={items.length === 0 ? id : undefined}
                            onClick={() => add(blocks[0])}
                        >
                            <PlusIcon aria-hidden="true" data-icon="inline-start" />
                            {addLabel}
                        </Button>
                    ) : (
                        <BlockPicker
                            component={component}
                            label={addLabel}
                            id={items.length === 0 ? id : undefined}
                            offered={offered}
                            onPick={add}
                        />
                    ))}
            </div>
            <FieldHelperText component={component} id={id} value={value} />
            <FieldError id={errorId(id)}>{error}</FieldError>
        </FieldSet>
    );
}

type PickerProps = {
    component: Builder;
    /** The trigger's label. */
    label: string;
    id?: string;
    /** Whether the list takes another block of the type. */
    offered: (block: BuilderBlock) => boolean;
    onPick: (block: BuilderBlock) => void;
};

/**
 * The types of block to add, by group, those of no group first: a menu, or with `searchable`, a popover whose search
 * field filters them by label. A type that the list holds its `maxItems` of shows, but can't be picked.
 */
function BlockPicker({ component, label, id, offered, onPick }: PickerProps) {
    const t = useTranslator();
    const [open, setOpen] = useState(false);
    const groups = blockGroups(component.blocks);
    const layout = choiceLayout(gridColumns(component.blockPickerColumns ?? {}));
    const width = component.blockPickerWidth;
    const content = width ? cn('w-[calc(100vw-2rem)]', MAX_WIDTHS[width]) : 'min-w-56';
    const trigger = <Button type="button" variant="outline" size="sm" className="w-fit" id={id} />;
    const face = (block: BuilderBlock) => (
        <>
            {block.icon && <Icon name={block.icon} aria-hidden="true" />}
            {block.label}
        </>
    );
    const triggerFace = (
        <>
            <PlusIcon aria-hidden="true" data-icon="inline-start" />
            {label}
        </>
    );

    if (!component.searchable) {
        return (
            <DropdownMenu>
                <DropdownMenuTrigger render={trigger}>{triggerFace}</DropdownMenuTrigger>
                <DropdownMenuContent align="start" className={content}>
                    {groups.map(({ heading, blocks }) => (
                        <DropdownMenuGroup key={heading ?? ''}>
                            {heading && <DropdownMenuLabel>{heading}</DropdownMenuLabel>}
                            <div role="none" className={cn(layout.className, 'gap-1')} style={layout.style}>
                                {blocks.map((block) => (
                                    <DropdownMenuItem
                                        key={block.name}
                                        disabled={!offered(block)}
                                        onSelect={() => onPick(block)}
                                    >
                                        {face(block)}
                                    </DropdownMenuItem>
                                ))}
                            </div>
                        </DropdownMenuGroup>
                    ))}
                </DropdownMenuContent>
            </DropdownMenu>
        );
    }

    return (
        <Popover open={open} onOpenChange={setOpen}>
            <PopoverTrigger render={trigger}>{triggerFace}</PopoverTrigger>
            <PopoverContent align="start" className={cn(content, 'p-0')}>
                <Command>
                    <CommandInput
                        aria-label={t('forms.fields.builder.search')}
                        placeholder={t('forms.fields.builder.search')}
                    />
                    <CommandEmpty>{t('forms.fields.builder.empty')}</CommandEmpty>
                    <CommandList>
                        {groups.map(({ heading, blocks }) => (
                            <CommandGroup
                                key={heading ?? ''}
                                heading={heading}
                                className={cn(layout.className, 'gap-1', heading && '[&>:first-child]:col-span-full')}
                                style={layout.style}
                            >
                                {blocks.map((block) => (
                                    <CommandItem
                                        key={block.name}
                                        value={block.name}
                                        keywords={[block.label]}
                                        disabled={!offered(block)}
                                        onSelect={() => {
                                            setOpen(false);
                                            onPick(block);
                                        }}
                                    >
                                        {face(block)}
                                    </CommandItem>
                                ))}
                            </CommandGroup>
                        ))}
                    </CommandList>
                </Command>
            </PopoverContent>
        </Popover>
    );
}

/** The types of block by their group's heading, in the order the groups first come, those of no group first. */
export function blockGroups(blocks: BuilderBlock[]): { heading?: string; blocks: BuilderBlock[] }[] {
    const groups: { heading?: string; blocks: BuilderBlock[] }[] = [{ blocks: [] }];
    for (const block of blocks) {
        const heading = block.group ?? undefined;
        let group = groups.find((candidate) => candidate.heading === heading);
        if (!group) {
            group = { heading, blocks: [] };
            groups.push(group);
        }
        group.blocks.push(block);
    }
    return groups.filter((group) => group.blocks.length > 0);
}

function isItem(value: unknown): value is Item {
    return typeof value === 'object' && value !== null && !Array.isArray(value);
}
