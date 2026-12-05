import { Link, usePage } from '@inertiajs/react';
import { cn } from 'cn';
import type { ReactNode } from 'react';
import { isPanelUrl } from '@/components/actions/action-trigger';
import { IconEntryContent } from '@/components/entries/icon-entry';
import { ImageEntryContent } from '@/components/entries/image-entry';
import { KeyValueEntryContent } from '@/components/entries/key-value-entry';
import { RepeatableEntryContent, type RenderSchema } from '@/components/entries/repeatable-entry';
import { CopyButton, TextEntryContent } from '@/components/entries/text-entry';
import { HostComponent } from '@/components/host-component';
import { Field, FieldDescription, FieldTitle } from '@/components/ui/field';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import type { CustomEntryProps } from '@/lib/registry';
import { isSafeUrl } from '@/lib/url';
import { isCustomEntry, type Alignment, type CustomEntry, type EntryComponent } from '@/types';

// A value lies in a flex box, which `items-*` aligns, and its text lines, which `text-*` aligns.
const alignments: Record<Alignment, string> = {
    start: 'items-start text-start',
    center: 'items-center text-center',
    end: 'items-end text-end',
};

type Props = {
    /** A built-in entry, or one that a component of the host's asset module renders. */
    component: EntryComponent | CustomEntry;
    /** The entry's value in the record. */
    value: unknown;
    /** The URL that the server gave the entry on this record, if any. */
    url?: string;
    /** Renders a repeatable entry's children for each of its records. Only an infolist has one. */
    renderSchema?: RenderSchema;
};

/**
 * An entry's value under its label, or beside it with `inlineLabel`, aligned by `alignment`, with its helper text. A
 * `hiddenLabel` is only read out. A URL links the value, with an Inertia visit to a page of the panel, a `copyable`
 * text entry has a copy button beside it, and `tooltip` shows on hover or focus of the value, whose link or a button
 * around it is the tooltip's trigger. It has no control, and no value in a form store.
 */
export function EntryView({ component, value, url, renderSchema }: Props) {
    const { panel } = usePage().props;
    const { name, label, hiddenLabel, inlineLabel, helperText, tooltip, alignment } = component;
    const labelId = `${name}-label`;
    const shown = <EntryContent component={component} value={value} renderSchema={renderSchema} />;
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
    if (!isCustomEntry(component) && component.component === 'TextEntry' && component.copyable) {
        content = (
            <div className="flex items-start gap-1">
                {content}
                <CopyButton label={label} value={value} />
            </div>
        );
    }
    return (
        <Field role="group" aria-labelledby={labelId} orientation={inlineLabel ? 'horizontal' : 'vertical'}>
            <FieldTitle id={labelId} className={cn(hiddenLabel && 'sr-only', inlineLabel && 'w-1/3 shrink-0')}>
                {label}
            </FieldTitle>
            <div className={cn('flex min-w-0 flex-1 flex-col gap-1', alignment && alignments[alignment])}>
                {content}
                {helperText && <FieldDescription>{helperText}</FieldDescription>}
            </div>
        </Field>
    );
}

function EntryContent({ component, value, renderSchema }: Omit<Props, 'url'>) {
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
        case 'RepeatableEntry':
            return (
                renderSchema && (
                    <RepeatableEntryContent component={component} value={value} renderSchema={renderSchema} />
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

function unreachable(component: never): never {
    throw new Error(`Unhandled entry ${JSON.stringify(component)}`);
}
