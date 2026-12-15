import {
    isObject,
    errorId,
    initialValues,
    MAX_WIDTHS,
    shownFields,
    type Builder,
    type BuilderBlock,
    type FormValues,
} from '@halogenhq/core';
import { choiceLayout, gridColumns } from '@halogenhq/core/grid';
import { PencilIcon, PlusIcon } from 'lucide-react';
import { cloneElement, useId, useMemo, useState, type CSSProperties, type ReactElement, type ReactNode } from 'react';
import { controlSurface } from '@/components/fields/control-state';
import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
import {
    AddButton,
    addAlignment,
    ItemActions,
    ItemButton,
    ItemList,
    itemsOf,
    type ListAbilities,
    listAbilities,
    listEdits,
    type ListEdits,
    type ListFieldProps,
    ListItem,
    useItem,
    useItemContext,
    useItemKeys,
} from '@/components/fields/item-list';
import { RepeaterItem } from '@/components/fields/repeater';
import { SortableHandle, SortableInstructions } from '@/components/fields/sortable';
import type { FormContext } from '@/components/form/form-field';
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
import { useFormSelector } from '@/hooks/use-form-store';
import { useListAnnouncement } from '@/hooks/use-list-announcement';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

// `type` is the block type's name, and `data` the values of its fields.
type Block = { type?: string; data?: FormValues };

// A block's fields evaluate their conditions over its `data`, and show the server's errors under their path, such as
// `content.1.data.title`. A block of a type that the builder doesn't declare shows no fields.
export function BuilderField({ component, context, id, error, disabled }: ListFieldProps<'Builder'>) {
    const { store, operation } = context;
    const { name, label, maxItems, addActionLabel, blocks } = component;
    const t = useTranslator();
    const instructions = useId();
    const types = useFormSelector(store, (form) => itemsOf(form, name).map(typeOf));
    const count = types.length;
    const [keys, setKeys, initial] = useItemKeys(count);
    const [editing, setEditing] = useState<ReadonlySet<string>>(new Set());
    const offered = (block: BuilderBlock) =>
        block.maxItems == null || types.filter((type) => type === block.name).length < block.maxItems;
    const can = listAbilities(component, disabled, maxItems != null && count >= maxItems);
    can.add &&= blocks.some(offered);
    const edit = listEdits<Block>(store, component, keys, setKeys);
    const showForm = (key: string) => setEditing((all) => new Set([...all, key]));
    // The block's form shows at once.
    const add = (index: number) => (block: BuilderBlock) =>
        showForm(
            edit.insert(index, {
                type: block.name,
                data: initialValues(shownFields(block.children, operation)),
            }),
        );
    const addLabel = addActionLabel ?? t('forms.fields.repeater.add', { label });
    const headingOf = (index: number) => {
        const type = types[index];
        const name = blocks.find((block) => block.name === type)?.label ?? type;
        return component.withoutBlockNumbers
            ? name
            : t('forms.fields.builder.item', { label: name, position: index + 1 });
    };
    // Adds the builder's only type, or opens the picker.
    const adder = (index: number, trigger: ReactElement<{ onClick?: () => void }>, face: ReactNode) =>
        blocks.length === 1 ? (
            cloneElement(trigger, { onClick: () => add(index)(blocks[0]) }, face)
        ) : (
            <BlockPicker component={component} trigger={trigger} face={face} offered={offered} onPick={add(index)} />
        );

    const body = (
        <ItemList
            keys={keys}
            reorderable={can.reorder}
            onReorder={edit.reorder}
            labelOf={headingOf}
            className="grid grid-cols-1 gap-3"
        >
            {(index, key, sortable) => {
                const block = blocks.find(({ name }) => name === types[index]);
                const betweenLabel = t('forms.fields.repeater.add_between', { label: headingOf(index) });
                return (
                    <ListItem key={key} value={key} sortable={sortable}>
                        <BlockItem
                            component={component}
                            context={context}
                            block={block}
                            id={`${id}.${index}`}
                            index={index}
                            count={count}
                            heading={headingOf(index)}
                            handle={
                                sortable && (
                                    <SortableHandle value={key} label={headingOf(index)} instructions={instructions} />
                                )
                            }
                            collapsed={!!component.collapsed && initial.has(key)}
                            editing={editing.has(key)}
                            onEdit={disabled ? undefined : () => showForm(key)}
                            can={can}
                            edit={edit}
                            clone={
                                block && offered(block)
                                    ? () => {
                                          const item = itemsOf(store.getSnapshot(), name)[index] as Block;
                                          edit.insert(index + 1, structuredClone(item));
                                      }
                                    : undefined
                            }
                        />
                        {can.add && component.addBetween && index < count - 1 && (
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
                {count > 0 && body}
                {can.add &&
                    (blocks.length === 1 ? (
                        <AddButton
                            id={count === 0 ? id : undefined}
                            alignment={component.addActionAlignment}
                            onClick={() => add(count)(blocks[0])}
                        >
                            {addLabel}
                        </AddButton>
                    ) : (
                        adder(
                            count,
                            <Button
                                type="button"
                                variant="outline"
                                size="sm"
                                className={cn(
                                    'h-control-sm w-fit',
                                    addAlignment(component.addActionAlignment),
                                    controlSurface,
                                )}
                                id={count === 0 ? id : undefined}
                            />,
                            <>
                                <PlusIcon aria-hidden="true" data-icon="inline-start" />
                                {addLabel}
                            </>,
                        )
                    ))}
            </div>
            {can.reorder && <SortableInstructions id={instructions} />}
            <FieldHelperText component={component} id={id} />
            <FieldError id={errorId(id)}>{error}</FieldError>
        </FieldSet>
    );
}

type BlockItemProps = {
    component: Builder;
    context: FormContext;
    // Nothing for a type that the builder doesn't declare.
    block?: BuilderBlock;
    id: string;
    index: number;
    count: number;
    heading: string;
    handle: ReactNode;
    collapsed: boolean;
    // Shows the block's form rather than its preview.
    editing: boolean;
    onEdit?: () => void;
    can: ListAbilities;
    edit: ListEdits<Block>;
    clone?: () => void;
};

function BlockItem({
    component,
    context,
    block,
    id,
    index,
    count,
    heading,
    handle,
    collapsed,
    editing,
    onEdit,
    can,
    edit,
    clone,
}: BlockItemProps) {
    const t = useTranslator();
    const { item, error, invalid } = useItem(context.store, component.name, index);
    // A block that fails validation shows its form, where its errors are.
    const previewing = !!component.blockPreviews && !editing && !invalid;
    const inner = useItemContext(
        context,
        item,
        `${id}.data.`,
        `${context.fieldPath ?? ''}${component.name}.${block?.name}.`,
        previewing ? 'view' : context.operation,
    );
    const columns = useMemo(() => gridColumns(block?.columns ?? {}), [block]);
    return (
        <RepeaterItem
            heading={heading}
            handle={handle}
            icon={
                component.blockIcons && block?.icon ? (
                    <Icon name={block.icon} aria-hidden="true" className="size-4 text-muted-foreground" />
                ) : undefined
            }
            collapsible={!!component.collapsible}
            collapsed={collapsed}
            truncate={!component.withoutBlockLabelTruncation}
            invalid={invalid}
            error={error}
            errorId={errorId(id)}
            actions={
                <ItemActions
                    index={index}
                    count={count}
                    heading={heading}
                    can={can}
                    edit={edit}
                    clone={clone}
                    confirm={!!component.requiresDeleteConfirmation}
                    before={
                        previewing &&
                        block &&
                        onEdit && (
                            <ItemButton label={t('forms.fields.builder.edit', { label: heading })} onClick={onEdit}>
                                <PencilIcon />
                            </ItemButton>
                        )
                    }
                />
            }
        >
            {block && context.renderItems(block.children, columns, inner)}
        </RepeaterItem>
    );
}

function typeOf(item: unknown): string {
    return isObject(item) ? String(item.type ?? '') : '';
}

type PickerProps = {
    component: Builder;
    trigger: ReactElement;
    face: ReactNode;
    offered: (block: BuilderBlock) => boolean;
    onPick: (block: BuilderBlock) => void;
};

// A type that the list holds its `maxItems` of shows, but can't be picked.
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

// In the order that the groups first come, the types of no group first.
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
