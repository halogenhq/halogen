import {
    descriptionId,
    errorId,
    initialValues,
    shownFields,
    type Builder,
    type BuilderBlock,
    type FieldProps,
    type FormStore,
} from '@halogenhq/core';
import type { FormDataConvertible } from '@inertiajs/core';
import { ArrowDownIcon, ArrowUpIcon, CopyIcon, PlusIcon, Trash2Icon } from 'lucide-react';
import type { ReactNode } from 'react';
import { FieldHeading } from '@/components/fields/field-label';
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
import { Button } from '@/components/ui/button';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuItem,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { FieldDescription, FieldError, FieldSet } from '@/components/ui/field';
import { useTranslator } from '@/lib/i18n';

/** A block of the list: its type's name, and the values of that type's fields. */
type Block = { type?: FormDataConvertible; data?: FormDataConvertible };

type Props = FieldProps<Builder> & {
    /** The form's store, which each block's store narrows to the block's `data`. */
    store: FormStore;
    /** Renders the components of a block of the type `block` over its store, their controls' ids starting with `idPrefix`. */
    renderBlock: (block: BuilderBlock, store: FormStore, idPrefix: string) => ReactNode;
};

/**
 * A card per block of the list, each laying out the components of its type over the block's `data`, with the
 * repeater's buttons that move, clone, delete and collapse it, and a menu of the types of block to add, or a button
 * when there is one type. A block's fields evaluate their conditions over its `data`, and show the server's errors
 * under its path, such as `content.1.data.title`. A block of a type that the builder doesn't declare shows no fields.
 */
export function BuilderField(props: Props) {
    const { component, value, onChange, id, error, disabled, store, renderBlock } = props;
    const { label, helperText, maxItems, addActionLabel, blocks } = component;
    const t = useTranslator();
    const items = Array.isArray(value) ? (value as Block[]) : [];
    const [keys, setKeys, initial] = useItemKeys(items.length);
    const full = maxItems != null && items.length >= maxItems;
    const can = {
        add: !disabled && component.addable !== false && !full && blocks.length > 0,
        delete: !disabled && component.deletable !== false,
        reorder: !disabled && component.reorderable !== false,
        clone: !disabled && !!component.cloneable && !full,
    };

    const write = (next: Block[], nextKeys: string[]) => {
        setKeys(nextKeys);
        onChange(next as FormDataConvertible);
    };
    const add = (block: BuilderBlock) =>
        write(
            [...items, { type: block.name, data: initialValues(shownFields(block.children, store.operation)) }],
            [...keys, newKey()],
        );
    const move = (index: number, to: number) => write(swap(items, index, to), swap(keys, index, to));
    const addLabel = addActionLabel ?? t('forms.fields.repeater.add', { label });
    const addTrigger = (
        <Button type="button" variant="outline" size="sm" className="w-fit" id={items.length === 0 ? id : undefined} />
    );

    return (
        <FieldSet data-invalid={!!error}>
            <FieldHeading component={component} id={id} legendId={`${id}-legend`} />
            <div role="group" aria-labelledby={`${id}-legend`} className="grid gap-3">
                {items.map((item, index) => {
                    const path = `${component.name}.${index}`;
                    const block = blocks.find(({ name }) => name === item.type);
                    const heading = t('forms.fields.builder.item', {
                        label: block?.label ?? String(item.type ?? ''),
                        position: index + 1,
                    });
                    const data = isItem(item.data) ? item.data : {};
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
                                    {can.clone && block && (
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
                                renderBlock(
                                    block,
                                    itemStore(store, block.children, `${path}.data`, data, disabled, t, (next) =>
                                        onChange(
                                            items.map((other, at) =>
                                                at === index ? { ...item, data: next } : other,
                                            ) as FormDataConvertible,
                                        ),
                                    ),
                                    `${id}.${index}.data.`,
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
                        <DropdownMenu>
                            <DropdownMenuTrigger render={addTrigger}>
                                <PlusIcon aria-hidden="true" data-icon="inline-start" />
                                {addLabel}
                            </DropdownMenuTrigger>
                            <DropdownMenuContent align="start">
                                {blocks.map((block) => (
                                    <DropdownMenuItem key={block.name} onSelect={() => add(block)}>
                                        {block.label}
                                    </DropdownMenuItem>
                                ))}
                            </DropdownMenuContent>
                        </DropdownMenu>
                    ))}
            </div>
            {helperText && <FieldDescription id={descriptionId(id)}>{helperText}</FieldDescription>}
            <FieldError id={errorId(id)}>{error}</FieldError>
        </FieldSet>
    );
}

function isItem(value: unknown): value is Item {
    return typeof value === 'object' && value !== null && !Array.isArray(value);
}
