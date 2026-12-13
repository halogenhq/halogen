import {
    isCustomEntry,
    isSafeUrl,
    unreachable,
    type Alignment,
    type CustomEntry,
    type CustomEntryProps,
    type EntryAction,
    type EntryComponent,
} from '@halogenhq/core';
import { Link, usePage } from '@inertiajs/react';
import { lazy, type ReactNode } from 'react';
import { Suspense } from '@/components/suspense';
import { isPanelUrl } from '@/components/actions/action-trigger';
import { ColorEntryContent } from '@/components/entries/color-entry';
import { IconEntryContent } from '@/components/entries/icon-entry';
import { ImageEntryContent } from '@/components/entries/image-entry';
import { KeyValueEntryContent } from '@/components/entries/key-value-entry';
import { RepeatableEntryContent, type RenderSchema } from '@/components/entries/repeatable-entry';
import { CopyButton, TextEntryContent } from '@/components/entries/text-entry';
import { HostComponent } from '@/components/host-component';
import { Field, FieldDescription, FieldTitle } from '@/components/ui/field';
import { Skeleton } from '@/components/ui/skeleton';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import { cn } from '@/lib/cn';

// Loaded on the first page that shows code, since it brings CodeMirror.
const CodeEntryContent = lazy(() =>
    import('@/components/entries/code-entry').then((module) => ({ default: module.CodeEntryContent })),
);

// A value lies in a flex box, which `items-*` aligns, and its text lines, which `text-*` aligns.
const alignments: Record<Alignment, string> = {
    start: 'items-start text-start',
    center: 'items-center text-center',
    end: 'items-end text-end',
};

/** Renders the trigger of an entry's suffix action on the record. Only a record's View page runs one. */
export type RenderSuffixAction = (action: EntryAction) => ReactNode;

type Props = {
    /** A built-in entry, or one that a component of the host's asset module renders. */
    component: EntryComponent | CustomEntry;
    /** The entry's value in the record. */
    value: unknown;
    /** The URL that the server gave the entry on this record, if any. */
    url?: string;
    /** Renders a repeatable entry's children for each of its items. Only an infolist has one. */
    renderSchema?: RenderSchema;
    /** Renders the entry's suffix action, which the server sent with its state on the record. */
    renderSuffixAction?: RenderSuffixAction;
    // Whether the entry sits inside a card, where a repeatable entry's items are rows rather than cards of their own.
    nested?: boolean;
};

/**
 * An entry's value, in the page's foreground, under its small muted label, or beside it with `inlineLabel` in a label
 * column of one width, which keeps the values of an infolist's inline entries in line. `alignment` aligns the value,
 * and its helper text follows it. A `hiddenLabel` is only read out. A URL links the value, with an Inertia visit to a
 * page of the panel, a `copyable` text, color or code entry has a copy button beside it, a `suffixAction` follows the
 * value as the record offers it, and `tooltip` shows on hover or focus of the value, whose link or a button around it
 * is the tooltip's trigger. It has no control, and no value in a form store.
 */
export function EntryView({ component, value, url, renderSchema, renderSuffixAction, nested }: Props) {
    const { panel } = usePage().props;
    const { name, label, hiddenLabel, inlineLabel, helperText, tooltip, alignment } = component;
    const labelId = `${name}-label`;
    const shown = <EntryContent component={component} value={value} renderSchema={renderSchema} nested={nested} />;
    const href = url && isSafeUrl(url) ? url : undefined;
    const newTab = !!component.shouldOpenUrlInNewTab;
    let content: ReactNode = href ? link(href, newTab, panel.path, shown) : shown;
    if (tooltip) {
        // A tooltip shows on hover and on focus of its trigger, which it describes: the value's link, or a button.
        content = (
            <Tooltip>
                <TooltipTrigger
                    render={href ? link(href, newTab, panel.path) : undefined}
                    className={href ? undefined : 'block min-w-0 cursor-default text-start'}
                >
                    {shown}
                </TooltipTrigger>
                <TooltipContent>{tooltip}</TooltipContent>
            </Tooltip>
        );
    }
    const copyable = !isCustomEntry(component) && 'copyable' in component && !!component.copyable;
    const suffix =
        !isCustomEntry(component) && component.suffixAction?.state && renderSuffixAction?.(component.suffixAction);
    if (copyable || suffix) {
        content = (
            <div className="flex min-w-0 items-start gap-1">
                <div className="min-w-0">{content}</div>
                {copyable && <CopyButton label={label} value={value} />}
                {suffix}
            </div>
        );
    }
    return (
        // An inline label keeps its column, which the registry's horizontal field would grow, level with the value's
        // first line.
        <Field
            role="group"
            aria-labelledby={labelId}
            orientation={inlineLabel ? 'horizontal' : 'vertical'}
            className={cn(inlineLabel && 'items-start')}
        >
            <FieldTitle
                id={labelId}
                className={cn(
                    'text-xs font-medium text-muted-foreground',
                    hiddenLabel && 'sr-only',
                    inlineLabel && 'w-32 flex-none! pt-0.5 sm:w-40',
                )}
            >
                {label}
            </FieldTitle>
            <div className={cn('flex min-w-0 flex-1 flex-col gap-1', alignment && alignments[alignment])}>
                {content}
                {helperText && <FieldDescription>{helperText}</FieldDescription>}
            </div>
        </Field>
    );
}

function EntryContent({ component, value, renderSchema, nested }: Omit<Props, 'url' | 'renderSuffixAction'>) {
    if (isCustomEntry(component)) {
        return <HostComponent<CustomEntryProps> name={component.component} props={{ component, value }} />;
    }
    switch (component.component) {
        case 'TextEntry':
            return <TextEntryContent component={component} value={value} />;
        case 'IconEntry':
            return <IconEntryContent component={component} value={value} />;
        case 'KeyValueEntry':
            return <KeyValueEntryContent component={component} value={value} />;
        case 'ImageEntry':
            return <ImageEntryContent component={component} value={value} />;
        case 'ColorEntry':
            return <ColorEntryContent component={component} value={value} />;
        case 'CodeEntry':
            return (
                <Suspense fallback={<Skeleton aria-hidden className="h-16 w-full" />}>
                    <CodeEntryContent component={component} value={value} />
                </Suspense>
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

/** `content` as a link to `url`, in a new tab, or with an Inertia visit when it is a page of the panel. */
function link(url: string, newTab: boolean, panelPath: string, content?: ReactNode) {
    const className = 'block min-w-0 underline-offset-4 hover:underline [&_p]:text-primary-text';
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
