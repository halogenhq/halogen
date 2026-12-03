import { Link, usePage } from '@inertiajs/react';
import { cn } from 'cn';
import type { ReactNode } from 'react';
import { isPanelUrl } from '@/components/actions/action-trigger';
import { TextEntryContent } from '@/components/entries/text-entry';
import { Field, FieldDescription, FieldTitle } from '@/components/ui/field';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import type { Alignment, EntryComponent } from '@/types';

const alignments: Record<Alignment, string> = { start: 'text-start', center: 'text-center', end: 'text-end' };

type Props = {
    component: EntryComponent;
    /** The entry's value in the record. */
    value: unknown;
    /** The URL that the server gave the entry on this record, if any. */
    url?: string;
};

/**
 * An entry's value under its label, or beside it with `inlineLabel`, aligned by `alignment`, with its helper text. A
 * `hiddenLabel` is only read out. A URL links the value, with an Inertia visit to a page of the panel, and `tooltip`
 * shows on hover of the value. It has no control, and no value in a form store.
 */
export function EntryView({ component, value, url }: Props) {
    const { panel } = usePage().props;
    const { name, label, hiddenLabel, inlineLabel, helperText, tooltip, alignment } = component;
    const labelId = `${name}-label`;
    let content: ReactNode = <EntryContent component={component} value={value} />;
    if (url) {
        content = link(url, !!component.shouldOpenUrlInNewTab, panel.path, content);
    }
    if (tooltip) {
        content = (
            <Tooltip>
                <TooltipTrigger render={<div />}>{content}</TooltipTrigger>
                <TooltipContent>{tooltip}</TooltipContent>
            </Tooltip>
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

function EntryContent({ component, value }: { component: EntryComponent; value: unknown }) {
    switch (component.component) {
        case 'TextEntry':
            return <TextEntryContent component={component} value={value} />;
        default:
            return unreachable(component.component);
    }
}

/** `content` as a link to `url`, in a new tab, or with an Inertia visit when it is a page of the panel. */
function link(url: string, newTab: boolean, panelPath: string, content: ReactNode) {
    const className = 'block underline-offset-4 hover:underline [&>p]:text-primary';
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
