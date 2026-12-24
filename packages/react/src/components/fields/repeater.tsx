import {
    isBlankText,
    errorId,
    initialValues,
    shownFields,
    type Alignment,
    type Component,
    type FormValues,
    type Repeater,
    type RepeaterColumn,
    type Translator,
} from '@halogenhq/core';
import { choiceLayout, gridColumns } from '@halogenhq/core/grid';
import { ChevronDownIcon } from 'lucide-react';
import { useEffect, useId, useMemo, useRef, useState, type CSSProperties, type ReactNode } from 'react';
import { flushSync } from 'react-dom';
import { FieldHeading, FieldHelperText, LEGEND_ROW, RequiredMark } from '@/components/fields/field-label';
import {
    AddBetween,
    AddButton,
    ExtraActions,
    ItemActions,
    ItemList,
    itemsOf,
    type ListAbilities,
    listAbilities,
    type ListEdits,
    type ListFieldProps,
    ListItem,
    useItem,
    useItemKeys,
    useListEdits,
} from '@/components/fields/item-list';
import { SortableHandle, SortableInstructions } from '@/components/fields/sortable';
import { SharedTips } from '@/components/patterns/tip';
import { Button } from '@/components/patterns/button';
import { Collapsible, CollapsibleContent, CollapsibleTrigger } from '@/components/ui/collapsible';
import { FieldError, FieldSet } from '@/components/ui/field';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { useFormSelector } from '@/hooks/use-form-store';
import { useItemContext } from '@/hooks/use-item-context';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

// An item's fields evaluate their conditions over the item, and show the server's errors under their path, such as
// `members.1.name`. A collapsed item keeps its fields mounted, and expands when one of them has an error or fails the
// browser's validation.
export function RepeaterField({ component, context, id, error, disabled }: ListFieldProps<'Repeater'>) {
    const { store, operation } = context;
    const { name, label, maxItems, addActionLabel } = component;
    const t = useTranslator();
    const instructions = useId();
    const count = useFormSelector(store, (form) => itemsOf(form, name).length);
    const [keys, setKeys, initial] = useItemKeys(count);
    const can = listAbilities(component, disabled, maxItems != null && count >= maxItems);
    const [edit, root] = useListEdits<FormValues>(store, component, keys, setKeys);
    const itemAt = (index: number) => store.item(name, index).getSnapshot().values;
    const add = (index: number) => edit.insert(index, initialValues(shownFields(component.children, operation)));
    const list = {
        keys,
        reorderable: can.reorder,
        onReorder: edit.reorder,
    };
    const row = (index: number, key: string, sortable: boolean): RowProps => ({
        component,
        context,
        id: `${id}.${index}`,
        index,
        count,
        can,
        edit,
        add,
        clone: () => edit.insert(index + 1, structuredClone(itemAt(index))),
        itemKey: key,
        instructions: sortable ? instructions : undefined,
    });

    const grid = component.grid && !component.simple ? gridColumns(component.grid) : undefined;
    const layout = grid
        ? choiceLayout(grid)
        : { className: cn('grid grid-cols-1', component.compact ? 'gap-2' : 'gap-3') };
    const body = component.table?.length ? (
        <RepeaterTable component={component} sortable={can.reorder}>
            <ItemList {...list} render={<TableBody className="@max-xl/rows:block" />}>
                {(index, key, sortable) => <TableItem key={key} {...row(index, key, sortable)} />}
            </ItemList>
        </RepeaterTable>
    ) : (
        <ItemList
            {...list}
            orientation={grid ? 'grid' : 'vertical'}
            className={layout.className}
            style={'style' in layout ? (layout.style as CSSProperties) : undefined}
        >
            {(index, key, sortable) => (
                <CardItem
                    key={key}
                    {...row(index, key, sortable)}
                    collapsed={!!component.collapsed && initial.has(key)}
                    addsBetween={can.add && !!component.addBetween && !grid && index < count - 1}
                />
            )}
        </ItemList>
    );

    return (
        // A fieldset is at least as wide as its content, and an item's header doesn't wrap: on a phone the items would
        // widen the field past its column rather than cut their headings short.
        <FieldSet
            data-invalid={!!error}
            data-empty={count === 0 || undefined}
            className={cn('min-w-0', count === 0 && EMPTY)}
        >
            <FieldHeading component={component} id={id} legendId={`${id}-legend`} />
            <div
                ref={root}
                tabIndex={-1}
                role="group"
                aria-labelledby={`${id}-legend`}
                className="grid grid-cols-1 gap-3 outline-none"
            >
                {count > 0 && <SharedTips>{body}</SharedTips>}
                {can.add && (
                    <AddButton id={count === 0 ? id : undefined} onClick={() => add(count)}>
                        {addActionLabel ?? t('forms.fields.repeater.add', { label })}
                    </AddButton>
                )}
            </div>
            {can.reorder && <SortableInstructions id={instructions} />}
            <FieldHelperText component={component} id={id} />
            <FieldError id={errorId(id)}>{error}</FieldError>
        </FieldSet>
    );
}

// An empty list is one line, its label and its Add button.
const EMPTY = cn(LEGEND_ROW, 'justify-between [&>p]:basis-full [&>[role=alert]]:basis-full');

type RowProps = Pick<ListFieldProps<'Repeater'>, 'component' | 'context' | 'id'> & {
    index: number;
    count: number;
    can: ListAbilities;
    edit: ListEdits<FormValues>;
    add: (index: number) => void;
    clone: () => void;
    itemKey: string;
    // Those of the list's handles, in a list that reorders.
    instructions?: string;
};

function useRow({ component, context, id, index, count, can, edit, clone, itemKey, instructions }: RowProps) {
    const t = useTranslator();
    const { item, error, invalid } = useItem(context.store, component.name, index);
    const label = useFormSelector(item, (form) => itemLabelOf(form.values, component));
    const heading = headingOf(component, index, label, t);
    return {
        context: useItemContext(context, item, `${id}.`, `${context.fieldPath ?? ''}${component.name}.`),
        heading,
        invalid,
        error,
        errorId: errorId(id),
        handle: instructions !== undefined && (
            <SortableHandle value={itemKey} label={heading} instructions={instructions} />
        ),
        actions: (
            <>
                {component.extraItemActions && <ExtraActions actions={component.extraItemActions} item={item} />}
                <ItemActions
                    index={index}
                    count={count}
                    heading={heading}
                    can={can}
                    edit={edit}
                    clone={clone}
                    confirm={!!component.requiresDeleteConfirmation}
                />
            </>
        ),
    };
}

function CardItem({ collapsed, addsBetween, ...props }: RowProps & { collapsed: boolean; addsBetween: boolean }) {
    const { component, index, add, itemKey, instructions } = props;
    const t = useTranslator();
    const { context, invalid, ...row } = useRow(props);
    const columns = useMemo(() => gridColumns(component.columns), [component]);
    const content = context.renderItems(component.children, columns, context);
    return (
        <ListItem value={itemKey} sortable={instructions !== undefined}>
            {component.simple ? (
                <SimpleItem {...row}>{content}</SimpleItem>
            ) : (
                <RepeaterItem
                    {...row}
                    collapsible={!!component.collapsible}
                    collapsed={collapsed}
                    compact={!!component.compact}
                    invalid={invalid}
                >
                    {content}
                </RepeaterItem>
            )}
            {addsBetween && (
                <AddBetween
                    label={t('forms.fields.repeater.add_between', { label: row.heading })}
                    onClick={() => add(index + 1)}
                />
            )}
        </ListItem>
    );
}

// A cell holds one of the item's components, across the whole cell. The handle and the actions sit in a box of the
// inputs' height, at their top, on their middle. Where the table is too narrow for its columns, a row's cells wrap,
// each under its column's label, and the handle and the actions take the line over them.
function TableItem(props: RowProps) {
    const { component, itemKey, instructions } = props;
    const { context, handle, actions, error, errorId } = useRow(props);
    const columns = useMemo(() => gridColumns({}), []);
    const cells = useMemo(() => component.children.map((child) => [inCell(child)]), [component]);
    const y = component.compact ? 'py-1' : 'py-2';
    return (
        <ListItem
            value={itemKey}
            sortable={instructions !== undefined}
            render={
                <TableRow className="@max-xl/rows:relative @max-xl/rows:flex @max-xl/rows:flex-wrap @max-xl/rows:items-end @max-xl/rows:gap-x-2 @max-xl/rows:gap-y-3 @max-xl/rows:p-3" />
            }
        >
            {handle && (
                <TableCell
                    className={cn(
                        'w-0 pe-0 align-top @max-xl/rows:absolute @max-xl/rows:start-3 @max-xl/rows:top-3 @max-xl/rows:w-auto',
                        y,
                        STACKED,
                    )}
                >
                    <div className={CONTROL_ROW}>{handle}</div>
                </TableCell>
            )}
            {cells.map((cell, column) => (
                <TableCell
                    key={column}
                    className={cn(
                        'align-top',
                        component.compact ? 'p-1' : 'px-2 py-2',
                        CELL_ALIGNMENTS[component.table?.[column]?.alignment ?? 'start'],
                        STACKED,
                        component.table?.[column]?.width
                            ? '@max-xl/rows:w-(--column-width)'
                            : '@max-xl/rows:min-w-56 @max-xl/rows:flex-1',
                    )}
                    style={{ '--column-width': component.table?.[column]?.width } as CSSProperties}
                >
                    {component.table?.[column] && !component.table[column].hiddenHeaderLabel && (
                        <StackedLabel column={component.table[column]} />
                    )}
                    {context.renderItems(cell, columns, context)}
                </TableCell>
            ))}
            <TableCell
                className={cn(
                    'w-0 ps-0 align-top @max-xl/rows:-order-1 @max-xl/rows:w-full',
                    !handle && '@max-xl/rows:has-[>:only-child:empty]:hidden',
                    y,
                    STACKED,
                )}
            >
                <div className={cn(CONTROL_ROW, 'justify-end gap-1')}>{actions}</div>
                {error && <FieldError id={errorId}>{error}</FieldError>}
            </TableCell>
        </ListItem>
    );
}

const STACKED = '@max-xl/rows:max-w-full @max-xl/rows:p-0';

// Screen readers hear the field's own.
function StackedLabel({ column }: { column: RepeaterColumn }) {
    return (
        <span aria-hidden="true" className="mb-1.5 hidden text-start text-sm font-medium @max-xl/rows:block">
            {column.label}
            {column.required && <RequiredMark />}
        </span>
    );
}

function RepeaterTable({
    component,
    sortable,
    children,
}: {
    component: Repeater;
    sortable: boolean;
    children: ReactNode;
}) {
    const t = useTranslator();
    return (
        <div className="@container/rows overflow-hidden rounded-lg border">
            <Table className={cn('fields-fill @max-xl/rows:block', component.compact && 'text-sm')}>
                <TableHeader className="@max-xl/rows:hidden">
                    <TableRow>
                        {sortable && (
                            <TableHead className="w-0 pe-0">
                                <span className="sr-only">{t('forms.fields.sortable.column')}</span>
                            </TableHead>
                        )}
                        {component.table?.map((column, index) => (
                            <ColumnHead key={index} column={column} />
                        ))}
                        <TableHead className="w-0">
                            <span className="sr-only">{t('table.actions.label')}</span>
                        </TableHead>
                    </TableRow>
                </TableHeader>
                {children}
            </Table>
        </div>
    );
}

const ALIGNMENTS: Record<Alignment, string> = { start: 'text-start', center: 'text-center', end: 'text-end' };

// A text is aligned within its input, and a toggle or a checkbox within the cell. Stacked, each follows its label.
const CELL_ALIGNMENTS: Record<Alignment, string> = {
    start: '',
    center: '@xl/rows:text-center @xl/rows:[&_input]:text-center @xl/rows:[&_[data-orientation=horizontal]]:justify-center @xl/rows:[&_[data-slot=field-content]]:flex-none',
    end: '@xl/rows:text-end @xl/rows:[&_input]:text-end @xl/rows:[&_[data-orientation=horizontal]]:justify-end @xl/rows:[&_[data-slot=field-content]]:flex-none',
};

const CONTROL_ROW = 'flex h-8 items-center';

// The width is the column's minimum too, so that a narrow form scrolls the table sideways rather than squeeze a
// column's control.
function ColumnHead({ column }: { column: RepeaterColumn }) {
    return (
        <TableHead
            className={cn(
                column.alignment && ALIGNMENTS[column.alignment],
                column.wrapHeader && 'whitespace-normal',
                !column.width && 'min-w-56',
            )}
            style={column.width ? { width: column.width, minWidth: column.width } : undefined}
        >
            <span className={cn(column.hiddenHeaderLabel && 'sr-only')}>{column.label}</span>
            {column.required && <RequiredMark />}
        </TableHead>
    );
}

// The column's header shows the component's label, and screen readers hear it.
function inCell(component: Component): Component {
    return { ...component, hiddenLabel: true } as Component;
}

type ItemProps = {
    heading: string;
    // Such as a block's icon.
    icon?: ReactNode;
    // In a list that reorders.
    handle?: ReactNode;
    collapsible: boolean;
    collapsed: boolean;
    compact?: boolean;
    // One of the item's fields has an error, which expands it.
    invalid: boolean;
    // The error of the item itself, such as one that isn't an object.
    error?: string;
    errorId: string;
    actions: ReactNode;
    children: ReactNode;
};

export function RepeaterItem({
    heading,
    icon,
    handle,
    collapsible,
    collapsed,
    compact,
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
            <div
                className={cn('flex items-center gap-1 pe-1.5', compact ? 'py-1 ps-1.5' : 'py-1.5', !handle && 'ps-3')}
            >
                {handle}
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
                <div className={cn('grid grid-cols-1 border-t', compact ? 'gap-1.5 p-2' : 'gap-2 p-3')}>
                    {children}
                    {error && <FieldError id={errorId}>{error}</FieldError>}
                </div>
            </CollapsibleContent>
        </Collapsible>
    );
}

function SimpleItem({
    heading,
    handle,
    actions,
    error,
    errorId,
    children,
}: {
    heading: string;
    handle: ReactNode;
    actions: ReactNode;
    error?: string;
    errorId: string;
    children: ReactNode;
}) {
    return (
        <div role="group" aria-label={heading} className="grid gap-1">
            <div className="flex items-start gap-1">
                {handle}
                <div className="min-w-0 flex-1">{children}</div>
                {actions}
            </div>
            {error && <FieldError id={errorId}>{error}</FieldError>}
        </div>
    );
}

function itemLabelOf(item: FormValues, { itemLabel }: Repeater) {
    const value = itemLabel ? item[itemLabel] : undefined;
    return (typeof value === 'string' && !isBlankText(value)) || typeof value === 'number' ? String(value) : undefined;
}

// An item without its label yet is "Item 3", which already holds its number, so only a label takes one.
function headingOf({ itemNumbers }: Repeater, index: number, label: string | undefined, t: Translator) {
    if (label === undefined) return t('forms.fields.repeater.item', { position: index + 1 });
    return itemNumbers ? t('forms.fields.repeater.numbered', { position: index + 1, label }) : label;
}
