import { type ActivityChange, type FieldComponent, isPresented } from '@halogenhq/core';
import {
    changeOptionLabel,
    changeParts,
    type ChangeParts,
    heldItems,
    isLongChange,
    type ItemChange,
} from '@halogenhq/core/activity';
import { ArrowRightIcon, RotateCcwIcon } from 'lucide-react';
import type { ReactNode } from 'react';
import { FieldValue } from '@/components/entries/field-value';
import { Button } from '@/components/patterns/button';
import { Collapsible, CollapsibleContent, CollapsibleTrigger } from '@/components/ui/collapsible';
import { cn } from '@/lib/cn';
import { useFormattingLocale } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';

// The rest of a longer list waits behind a button.
const SHOWN_ITEMS = 10;

// Each value is formatted as the record's View page formats the field. One that the model keeps secret reads "changed".
export function ActivityChanges({
    changes,
    className,
    onRestore,
}: {
    changes: ActivityChange[];
    className?: string;
    // Restores one change, which the timeline offers on each that the viewer may restore.
    onRestore?: (field: string) => void;
}) {
    const t = useTranslator();
    if (changes.length === 0) return null;
    return (
        <dl className={cn('grid gap-2 text-sm', className)}>
            {changes.map((change) => (
                // The gap keeps a value clear of the restore button above it, as WCAG 2.5.8 asks of a small target.
                <div key={change.field} className={cn('min-w-0', onRestore && 'grid gap-1')}>
                    <dt className="flex items-center gap-1 text-xs font-medium text-muted-foreground">
                        {change.label}
                        {onRestore && change.restorable && (
                            <Button
                                variant="ghost"
                                size="icon-xs"
                                aria-label={t('activity.restore.field', { label: change.label })}
                                title={t('activity.restore.field', { label: change.label })}
                                onClick={() => onRestore(change.field)}
                            >
                                <RotateCcwIcon aria-hidden="true" />
                            </Button>
                        )}
                    </dt>
                    <dd className="min-w-0">
                        <ChangeDetail change={change} />
                    </dd>
                </div>
            ))}
        </dl>
    );
}

// What a change says under its field's label. `only` is the one side that an added or a removed item has.
function ChangeDetail({ change, only }: { change: ActivityChange; only?: 'old' | 'new' }) {
    const t = useTranslator();
    const locale = useFormattingLocale();
    if (change.masked) return <span className="text-muted-foreground italic">{t('activity.changed')}</span>;
    const parts = changeParts(change, t, locale);
    if (parts) return <PartsOfChange parts={parts} />;
    const [old, current] = [
        only !== 'new' && <ChangedValue key="old" change={change} old struck={!only} />,
        only !== 'old' && <ChangedValue key="new" change={change} />,
    ];
    if (isLongChange(change)) {
        return (
            <Disclosure label={t('activity.show_change')}>
                {old}
                {current}
            </Disclosure>
        );
    }
    return (
        <span className="flex flex-wrap items-center gap-x-2 gap-y-1">
            {old}
            {!only && <ArrowRightIcon aria-hidden="true" className="size-3.5 text-muted-foreground rtl:rotate-180" />}
            {current}
        </span>
    );
}

export function PartsOfChange({ parts }: { parts: ChangeParts }) {
    const t = useTranslator();
    if (parts.kind === 'items') {
        return (
            <div className="grid gap-2">
                <ItemList items={parts.items} />
                {parts.reordered && <p>{t('activity.items.reordered')}</p>}
            </div>
        );
    }
    const { added, removed } = parts;
    return (
        <ul className="grid gap-0.5 wrap-anywhere">
            {added.length > 0 && <li>{t('activity.items.added', { name: added.join(', ') })}</li>}
            {removed.length > 0 && (
                <li className="text-muted-foreground">{t('activity.items.removed', { name: removed.join(', ') })}</li>
            )}
        </ul>
    );
}

// The items under what each is named. `held` lists the items of one value, which no write added.
function ItemList({ items, held = false }: { items: ItemChange[]; held?: boolean }) {
    const t = useTranslator();
    const rest = items.slice(SHOWN_ITEMS);
    if (items.length === 0) return null;
    return (
        <>
            <ul className="grid gap-2">
                {items.slice(0, SHOWN_ITEMS).map(({ kind, name, changes }, index) => (
                    <li key={index} className={cn('min-w-0', kind === 'removed' && 'text-muted-foreground')}>
                        <p className="wrap-anywhere">
                            {held || kind === 'changed' ? name : t(`activity.items.${kind}`, { name })}
                        </p>
                        {changes.length > 0 && (
                            <dl className="mt-0.5 grid gap-0.5 border-s ps-3">
                                {changes.map((change) => (
                                    <div key={change.field} className="flex min-w-0 flex-wrap items-baseline gap-x-2">
                                        <dt className="text-muted-foreground">{change.label}</dt>
                                        <dd className="min-w-0">
                                            <ChangeDetail change={change} only={ONLY[kind]} />
                                        </dd>
                                    </div>
                                ))}
                            </dl>
                        )}
                    </li>
                ))}
            </ul>
            {rest.length > 0 && (
                <Disclosure label={t('activity.items.more', { count: rest.length })}>
                    <ItemList items={rest} held={held} />
                </Disclosure>
            )}
        </>
    );
}

const ONLY = { changed: undefined, added: 'new', removed: 'old' } as const;

function Disclosure({ label, children }: { label: string; children: ReactNode }) {
    return (
        <Collapsible>
            <CollapsibleTrigger render={<Button variant="link" size="sm" className="h-auto p-0" />}>
                {label}
            </CollapsibleTrigger>
            <CollapsibleContent className="mt-1 grid gap-1">{children}</CollapsibleContent>
        </Collapsible>
    );
}

function ChangedValue({
    change,
    old = false,
    struck = false,
}: {
    change: ActivityChange;
    old?: boolean;
    struck?: boolean;
}) {
    const shown = <ChangeValue change={change} value={old ? change.old : change.new} />;
    if (!old) return <ins className="min-w-0 no-underline">{shown}</ins>;
    return (
        <del
            className={cn('min-w-0 text-muted-foreground', struck ? 'decoration-muted-foreground/60' : 'no-underline')}
        >
            {shown}
        </del>
    );
}

// A value of a change, as the record's View page formats its field.
export function ChangeValue({ change, value }: { change: ActivityChange; value: unknown }) {
    const t = useTranslator();
    const locale = useFormattingLocale();
    const field = change.component as FieldComponent | undefined;
    if (value === null || value === undefined || value === '') {
        return <span className="text-muted-foreground italic">{t('activity.empty_value')}</span>;
    }
    const items = heldItems(change, value, t, locale);
    if (items) return <ItemList items={items} held />;
    const title = changeOptionLabel(change, value);
    if (field && isPresented(field)) {
        return <FieldValue component={{ ...field, hiddenLabel: true }} value={value} optionLabel={title} />;
    }
    const text = title ?? value;
    return <span className="wrap-anywhere">{typeof text === 'string' ? text : JSON.stringify(text)}</span>;
}
