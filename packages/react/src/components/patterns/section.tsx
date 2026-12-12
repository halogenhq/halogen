import { ChevronDownIcon } from 'lucide-react';
import { useState, type ReactNode } from 'react';
import { Collapsible, CollapsibleContent, CollapsibleTrigger } from '@/components/ui/collapsible';
import { cn } from '@/lib/cn';

/** How a section is drawn: a card, a card with tighter padding, or its content alone under its title. */
export type SectionVariant = 'card' | 'compact' | 'flat';

interface SectionProps {
    title?: ReactNode;
    description?: ReactNode;
    /** The header's actions, at its end. */
    actions?: ReactNode;
    variant?: SectionVariant;
    /** Sets the title and description beside the content once the section is wide enough for both. */
    aside?: boolean;
    /** Makes the title a trigger that shows and hides the content, open first unless `defaultOpen` is false. */
    collapsible?: boolean;
    defaultOpen?: boolean;
    className?: string;
    children?: ReactNode;
}

/** A section of a page, a form or a modal: a title, a description and actions above content laid out by its width. */
export function Section({
    title,
    description,
    actions,
    variant = 'card',
    aside = false,
    collapsible = false,
    defaultOpen = true,
    className,
    children,
}: SectionProps) {
    const [open, setOpen] = useState(defaultOpen);
    const heading = title && (
        <h2 className="section-title flex items-center gap-1.5">
            {collapsible ? (
                <CollapsibleTrigger className="group/section-trigger flex items-center gap-1.5 text-start">
                    {title}
                    <ChevronDownIcon
                        aria-hidden="true"
                        className="size-4 text-muted-foreground transition-transform group-data-open/section-trigger:rotate-180"
                    />
                </CollapsibleTrigger>
            ) : (
                title
            )}
        </h2>
    );
    const header = (title || description || actions) && (
        <div className="section-header">
            <div className="min-w-0">
                {heading}
                {description && <p className="section-description">{description}</p>}
            </div>
            {actions && <div className="flex shrink-0 items-center gap-2">{actions}</div>}
        </div>
    );
    const body = <div className="section-body">{children}</div>;
    const content = collapsible ? <CollapsibleContent>{body}</CollapsibleContent> : body;
    const layout = aside ? (
        <div className="section-aside">
            {header}
            {content}
        </div>
    ) : (
        <>
            {header}
            {content}
        </>
    );
    const classes = cn('section-card', className);
    const variantAttribute = variant === 'card' ? undefined : variant;
    return collapsible ? (
        <Collapsible
            open={open}
            onOpenChange={setOpen}
            render={<section />}
            data-halogen-section=""
            data-halogen-state={open ? 'expanded' : 'collapsed'}
            data-variant={variantAttribute}
            className={classes}
        >
            {layout}
        </Collapsible>
    ) : (
        <section
            data-halogen-section=""
            data-halogen-state="expanded"
            data-variant={variantAttribute}
            className={classes}
        >
            {layout}
        </section>
    );
}
