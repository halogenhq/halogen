import {
    entryOnRecord,
    inCurrency,
    isCustomEntry,
    isSafeUrl,
    ownCurrency,
    peekUrl,
    unreachable,
    type Alignment,
    type CustomEntry,
    type CustomEntryProps,
    type EntryAction,
    type EntryComponent,
    isPanelUrl,
} from '@halogenhq/core';
import { ENTRY_LABEL } from '@halogenhq/core/value-look';
import { Link } from '@inertiajs/react';
import type { ReactNode } from 'react';
import { BrowserSuspense } from '@/components/suspense';
import { ColorEntryContent } from '@/components/entries/color-entry';
import { FileEntryContent } from '@/components/entries/file-entry';
import { IconEntryContent } from '@/components/entries/icon-entry';
import { ImageEntryContent } from '@/components/entries/image-entry';
import { KeyValueEntryContent } from '@/components/entries/key-value-entry';
import { ProgressEntryContent } from '@/components/entries/progress-entry';
import { SparklineEntryContent } from '@/components/entries/sparkline-entry';
import { RepeatableEntryContent, type RenderSchema } from '@/components/entries/repeatable-entry';
import { CopyButton, TextEntryContent } from '@/components/entries/text-entry';
import { HostComponent } from '@/components/host-component';
import { Peek } from '@/components/peek';
import { FallbackLocale } from '@/components/patterns/fallback-locale';
import { Field, FieldDescription, FieldTitle } from '@/components/ui/field';
import { Skeleton } from '@/components/ui/skeleton';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import { cn } from '@/lib/cn';
import { lazyExport } from '@/lib/lazy';
import { usePanel } from '@/lib/panel-context';

// Loaded on the first page that shows code, since it brings CodeMirror.
const CodeEntryContent = lazyExport(() => import('@/components/entries/code-entry'), 'CodeEntryContent');

// A value lies in a flex box, which `items-*` aligns, and its text lines, which `text-*` aligns.
const alignments: Record<Alignment, string> = {
    start: 'items-start text-start',
    center: 'items-center text-center',
    end: 'items-end text-end',
};

// Only a record's View page runs a suffix action.
export type RenderSuffixAction = (action: EntryAction) => ReactNode;

type Props = {
    component: EntryComponent | CustomEntry;
    value: unknown;
    // As the server gave the entry on this record.
    url?: string;
    // What holds the entry's value, as the record or an item, with what the entry has on it: a maximum, a currency, a
    // color, an icon or a tooltip.
    values?: Readonly<Record<string, unknown>>;
    // Only an infolist renders a repeatable entry's children.
    renderSchema?: RenderSchema;
    renderSuffixAction?: RenderSuffixAction;
    // Whether the entry sits inside a card, where a repeatable entry's items are rows rather than cards of their own.
    nested?: boolean;
    // The locale that a translatable entry's value came from, where the page's content locale has none.
    fallback?: string;
    // Starts the ids of an entry in a list's item, such as `speakers.0.`.
    idPrefix?: string;
};

// An entry has no control and no value in a form store. An inline label keeps a column of one width, which keeps the
// values of an infolist's inline entries in line; a tooltip's trigger is the value's link, or a button around it.
export function EntryView({
    component: declared,
    value,
    url,
    values,
    renderSchema,
    renderSuffixAction,
    nested,
    fallback,
    idPrefix = '',
}: Props) {
    const panel = usePanel();
    const component = entryOnRecord(declared, value, values);
    const { name, label, hiddenLabel, inlineLabel, helperText, tooltip, alignment } = component;
    const labelId = `${idPrefix}${name}-label`;
    const href = url && isSafeUrl(url) ? url : undefined;
    const shown = (
        <EntryContent
            component={component}
            value={value}
            values={values}
            renderSchema={renderSchema}
            nested={nested}
            linked={!!href || !!tooltip}
        />
    );
    const newTab = !!component.openUrlInNewTab;
    let content: ReactNode = href ? link(href, newTab, panel.path, shown) : shown;
    const opensFiles = component.component === 'FileEntry' || ('openable' in component && component.openable === true);
    if (tooltip) {
        // A tooltip shows on hover and on focus of its trigger, which it describes: the value's link, or a button.
        content = (
            <Tooltip>
                <TooltipTrigger
                    // A button can't hold the files' own.
                    render={href ? link(href, newTab, panel.path) : opensFiles ? <div /> : undefined}
                    className={href ? undefined : 'relative block min-w-0 hit-area cursor-default text-start'}
                >
                    {shown}
                </TooltipTrigger>
                <TooltipContent>{tooltip}</TooltipContent>
            </Tooltip>
        );
    }
    const holdsControl =
        !!href ||
        !!tooltip ||
        opensFiles ||
        ('html' in component && !!component.html) ||
        ('phone' in component && !!component.phone);
    content = (
        <Peek url={values && peekUrl(values, name)} label={label} beside={holdsControl}>
            {content}
        </Peek>
    );
    const copyable = !isCustomEntry(component) && 'copyable' in component && !!component.copyable;
    const suffix =
        !isCustomEntry(component) && component.suffixAction?.state && renderSuffixAction?.(component.suffixAction);
    if (copyable || suffix || fallback) {
        content = (
            <div className="flex min-w-0 items-start gap-1">
                <div className={cn('min-w-0', component.component === 'CodeEntry' && 'flex-1')}>{content}</div>
                {fallback && <FallbackLocale locale={fallback} />}
                {copyable && <CopyButton label={label} value={value} />}
                {suffix}
            </div>
        );
    }
    return (
        // An inline label sits beside the value once their grid is `sm` wide, as one of a form does. It keeps its column,
        // level with the value's first line.
        <Field role="group" aria-labelledby={labelId} className={cn('gap-1', inlineLabel && '@sm:flex-row @sm:gap-2')}>
            <FieldTitle
                id={labelId}
                className={cn(
                    ENTRY_LABEL,
                    hiddenLabel && 'sr-only',
                    inlineLabel && '@sm:w-1/3! @sm:max-w-40 @sm:flex-none @sm:pt-0.5',
                )}
            >
                {label}
            </FieldTitle>
            <div
                className={cn(
                    'flex min-w-0 flex-1 flex-col gap-1',
                    (component.component === 'ImageEntry' || component.component === 'ColorEntry') && '@container',
                    alignment && alignments[alignment],
                )}
            >
                {content}
                {helperText && <FieldDescription>{helperText}</FieldDescription>}
            </div>
        </Field>
    );
}

function EntryContent({
    component,
    value,
    values,
    renderSchema,
    nested,
    linked,
}: Omit<Props, 'url' | 'renderSuffixAction' | 'idPrefix'> & { linked: boolean }) {
    if (isCustomEntry(component)) {
        return (
            <HostComponent<CustomEntryProps>
                name={component.component}
                props={{ component, props: component.props, value }}
            />
        );
    }
    switch (component.component) {
        case 'TextEntry':
            return (
                <TextEntryContent
                    component={inCurrency(component, ownCurrency(values, component.name))}
                    value={value}
                    linked={linked}
                />
            );
        case 'IconEntry':
            return <IconEntryContent component={component} value={value} />;
        case 'KeyValueEntry':
            return <KeyValueEntryContent component={component} value={value} />;
        case 'FileEntry':
            return <FileEntryContent component={component} value={value} />;
        case 'ImageEntry':
            return <ImageEntryContent component={component} value={value} />;
        case 'ColorEntry':
            return <ColorEntryContent component={component} value={value} />;
        case 'ProgressEntry':
            return <ProgressEntryContent component={component} value={value} values={values} />;
        case 'SparklineEntry':
            return <SparklineEntryContent component={component} value={value} />;
        case 'CodeEntry':
            return (
                <BrowserSuspense fallback={<Skeleton aria-hidden className="h-16 w-full" />}>
                    <CodeEntryContent component={component} value={value} />
                </BrowserSuspense>
            );
        case 'RepeatableEntry':
            return (
                renderSchema && (
                    <RepeatableEntryContent
                        component={component}
                        value={value}
                        renderSchema={renderSchema}
                        nested={nested}
                    />
                )
            );
        default:
            return unreachable(component);
    }
}

// A page of the panel opens with an Inertia visit.
function link(url: string, newTab: boolean, panelPath: string, content?: ReactNode) {
    const className = 'block min-w-0 underline underline-offset-4 [&_p]:text-primary-text';
    if (newTab) {
        return (
            <a href={url} target="_blank" rel="noopener noreferrer" className={className}>
                {content}
            </a>
        );
    }
    return isPanelUrl(url, panelPath) ? (
        <Link href={url} className={className}>
            {content}
        </Link>
    ) : (
        <a href={url} className={className}>
            {content}
        </a>
    );
}
