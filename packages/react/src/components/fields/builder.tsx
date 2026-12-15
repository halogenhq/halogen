import {
    isObject,
    errorId,
    initialValues,
    MAX_WIDTHS,
    shownFields,
    type Builder,
    type BuilderBlock,
    type FieldProps,
    type FormStore,
} from '@halogenhq/core';
import { choiceLayout, gridColumns } from '@halogenhq/core/grid';
import type { FormDataConvertible } from '@inertiajs/core';
import { PencilIcon, PlusIcon } from 'lucide-react';
import { cloneElement, useId, useState, type CSSProperties, type ReactElement, type ReactNode } from 'react';
import { controlSurface } from '@/components/fields/control-state';
import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
import {
    AddButton,
    addAlignment,
    ItemActions,
    ItemButton,
    ItemList,
    itemStore,
    listAbilities,
    listEdits,
    ListItem,
    useItemKeys,
} from '@/components/fields/item-list';
import { RepeaterItem, type Item } from '@/components/fields/repeater';
import { SortableInstructions } from '@/components/fields/sortable';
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
import { useListAnnouncement } from '@/hooks/use-list-announcement';
import { cn } from '@/lib/cn';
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
 * repeater's handle and buttons that move, clone, delete and collapse it, and a picker of the types of block to add,
 * or a button when there is one type, under the list at `addActionAlignment`, and with `addBetween`, between each two
 * blocks, where it adds the block picked. The picker shows each type's icon, under its group's heading, in the
 * builder's `blockPickerColumns` and up to its `blockPickerWidth`, filters them as the user types when `searchable`,
 * and no longer offers a type once the list holds its `maxItems`. A block's heading is its type's label and, unless
 * `withoutBlockNumbers` is set, its position, after its type's icon with `blockIcons`, on one line unless
 * `withoutBlockLabelTruncation` is set. With `blockPreviews`, a block shows its values as a View page would until the user
 * edits it. A block's fields evaluate their conditions over its `data`, and show the server's errors under their
 * path, such as `content.1.data.title`. A block of a type that the builder doesn't declare shows no fields.
 */
export function BuilderField(props: Props) {
    const { component, value, onChange, id, error, disabled, store, renderBlock } = props;
    const { label, maxItems, addActionLabel, blocks } = component;
    const t = useTranslator();
    const instructions = useId();
    const items = Array.isArray(value) ? (value as Block[]) : [];
    const [keys, setKeys, initial] = useItemKeys(items.length);
    const [editing, setEditing] = useState<ReadonlySet<string>>(new Set());
    const full = maxItems != null && items.length >= maxItems;
    const count = (block: BuilderBlock) => items.filter((item) => item.type === block.name).length;
    const offered = (block: BuilderBlock) => block.maxItems == null || count(block) < block.maxItems;
    const can = listAbilities(component, disabled, full);
    can.add &&= blocks.some(offered);
    const edit = listEdits(items, keys, (next, nextKeys) => {
        store.moveItems(
            component.name,
            nextKeys.map((key) => keys.indexOf(key)),
        );
        setKeys(nextKeys);
        onChange(next as FormDataConvertible);
    });
    /** Adds a block of the type `block` at `index`, whose form shows at once. */
    const add = (index: number) => (block: BuilderBlock) => {
        const data = initialValues(shownFields(block.children, store.operation));
        const key = edit.insert(index, { type: block.name, data });
        setEditing((all) => new Set([...all, key]));
    };
    const addLabel = addActionLabel ?? t('forms.fields.repeater.add', { label });
    const nameOf = (item: Block) => blocks.find(({ name }) => name === item.type)?.label ?? String(item.type ?? '');
    const headingOf = (index: number) =>
        component.withoutBlockNumbers
            ? nameOf(items[index])
            : t('forms.fields.builder.item', { label: nameOf(items[index]), position: index + 1 });
    /** What adds a block at `index`: `trigger` showing `face`, which adds the one type, or opens the picker. */
    const adder = (index: number, trigger: ReactElement<{ onClick?: () => void }>, face: ReactNode) =>
        blocks.length === 1 ? (
            cloneElement(trigger, { onClick: () => add(index)(blocks[0]) }, face)
        ) : (
            <BlockPicker component={component} trigger={trigger} face={face} offered={offered} onPick={add(index)} />
        );

    const body = (
        <ItemList
            keys={keys}
            instructions={instructions}
            reorderable={can.reorder}
            onReorder={edit.reorder}
            labelOf={headingOf}
            className="grid grid-cols-1 gap-3"
        >
            {(index, key, handle, sortable) => {
                const item = items[index];
                const path = `${component.name}.${index}`;
                const block = blocks.find(({ name }) => name === item.type);
                const heading = headingOf(index);
                const data = isObject(item.data) ? item.data : {};
                const invalid = Object.keys(store.errors).some((name) => name === path || name.startsWith(`${path}.`));
                // A block that fails validation shows its form, where its errors are.
                const previewing = !!component.blockPreviews && !editing.has(key) && !invalid;
                const siblings = items.flatMap((other, at) =>
                    at !== index && other.type === item.type && isObject(other.data) ? [other.data] : [],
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
                const betweenLabel = t('forms.fields.repeater.add_between', { label: heading });
                return (
                    <ListItem key={key} value={key} sortable={sortable}>
                        <RepeaterItem
                            heading={heading}
                            handle={handle}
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
                            collapsed={!!component.collapsed && initial.has(key)}
                            truncate={!component.withoutBlockLabelTruncation}
                            invalid={invalid}
                            error={store.errors[path]}
                            errorId={errorId(`${id}.${index}`)}
                            actions={
                                <ItemActions
                                    index={index}
                                    count={items.length}
                                    heading={heading}
                                    can={can}
                                    edit={edit}
                                    clone={
                                        block && offered(block)
                                            ? () => edit.insert(index + 1, structuredClone(item))
                                            : undefined
                                    }
                                    confirm={!!component.requiresDeleteConfirmation}
                                    before={
                                        previewing &&
                                        block &&
                                        !disabled && (
                                            <ItemButton
                                                label={t('forms.fields.builder.edit', { label: heading })}
                                                onClick={() => setEditing((all) => new Set([...all, key]))}
                                            >
                                                <PencilIcon />
                                            </ItemButton>
                                        )
                                    }
                                />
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
                        {can.add && component.addBetween && index < items.length - 1 && (
                            <div className="flex justify-center pt-3">
                                {adder(
                                    index + 1,
                                    <Button
                                        type="button"
                                        variant="ghost"
                                        size="icon-sm"
                                        aria-label={betweenLabel}
                                        title={betweenLabel}
                                    />,
                                    <PlusIcon aria-hidden="true" />,
                                )}
                            </div>
                        )}
                    </ListItem>
                );
            }}
        </ItemList>
    );

    return (
        <FieldSet data-invalid={!!error} className="min-w-0">
            <FieldHeading component={component} id={id} legendId={`${id}-legend`} />
            <div role="group" aria-labelledby={`${id}-legend`} className="grid grid-cols-1 gap-3">
                {items.length > 0 && body}
                {can.add &&
                    (blocks.length === 1 ? (
                        <AddButton
                            id={items.length === 0 ? id : undefined}
                            alignment={component.addActionAlignment}
                            onClick={() => add(items.length)(blocks[0])}
                        >
                            {addLabel}
                        </AddButton>
                    ) : (
                        adder(
                            items.length,
                            <Button
                                type="button"
                                variant="outline"
                                size="sm"
                                className={cn(
                                    'h-control-sm w-fit',
                                    addAlignment(component.addActionAlignment),
                                    controlSurface,
                                )}
                                id={items.length === 0 ? id : undefined}
                            />,
                            <>
                                <PlusIcon aria-hidden="true" data-icon="inline-start" />
                                {addLabel}
                            </>,
                        )
                    ))}
            </div>
            {can.reorder && <SortableInstructions id={instructions} />}
            <FieldHelperText component={component} id={id} value={value} />
            <FieldError id={errorId(id)}>{error}</FieldError>
        </FieldSet>
    );
}

type PickerProps = {
    component: Builder;
    /** The button that opens the picker, and what it shows. */
    trigger: ReactElement;
    face: ReactNode;
    /** Whether the list takes another block of the type. */
    offered: (block: BuilderBlock) => boolean;
    onPick: (block: BuilderBlock) => void;
};

/**
 * The types of block to add, by group, those of no group first: a menu, or with `searchable`, a popover whose search
 * field filters them by label. A type that the list holds its `maxItems` of shows, but can't be picked.
 */
function BlockPicker({ component, trigger, face, offered, onPick }: PickerProps) {
    const t = useTranslator();
    const announcement = useListAnnouncement();
    const [open, setOpen] = useState(false);
    const groups = blockGroups(component.blocks);
    const layout = choiceLayout(gridColumns(component.blockPickerColumns ?? {}));
    const width = component.blockPickerWidth;
    const content = width ? cn('w-screen-inset', MAX_WIDTHS[width]) : 'min-w-56';
    const option = (block: BuilderBlock) => (
        <>
            {block.icon && <Icon name={block.icon} aria-hidden="true" />}
            {block.label}
        </>
    );

    if (!component.searchable) {
        return (
            <DropdownMenu>
                <DropdownMenuTrigger render={trigger}>{face}</DropdownMenuTrigger>
                <DropdownMenuContent align="start" className={content}>
                    {groups.map(({ heading, blocks }) => (
                        <DropdownMenuGroup key={heading ?? ''}>
                            {heading && <DropdownMenuLabel>{heading}</DropdownMenuLabel>}
                            <div
                                role="none"
                                className={cn(layout.className, 'gap-1')}
                                style={layout.style as CSSProperties}
                            >
                                {blocks.map((block) => (
                                    <DropdownMenuItem
                                        key={block.name}
                                        disabled={!offered(block)}
                                        onSelect={() => onPick(block)}
                                    >
                                        {option(block)}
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
            <PopoverTrigger render={trigger}>{face}</PopoverTrigger>
            <PopoverContent align="start" className={cn(content, 'p-0')}>
                <Command announcement={announcement}>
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
                                style={layout.style as CSSProperties}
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
                                        {option(block)}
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
