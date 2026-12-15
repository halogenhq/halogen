import { ChevronDownIcon } from 'lucide-react';
import { useId, useState, type ComponentProps, type ReactNode } from 'react';
import { disclosureToggle } from '@/components/fields/control-state';
import { Button } from '@/components/ui/button';
import { Collapsible, CollapsibleContent, CollapsibleTrigger } from '@/components/ui/collapsible';
import { cn } from '@/lib/cn';

// A card, a card with tighter padding, or the content alone under its title.
export type SectionVariant = 'card' | 'compact' | 'flat';

// Names the section, which is a group that assistive technology announces by it, and the toggle that `collapsible`
// shows in its header, so a collapsible section has one. A collapsed section keeps its content mounted, so that its
// fields still submit.
type SectionTitle =
    | { title?: ReactNode; collapsible?: false }
    | { title: Exclude<ReactNode, boolean | null | undefined>; collapsible?: boolean };

export type SectionProps = Omit<
    ComponentProps<typeof Collapsible>,
    'title' | 'children' | 'render' | 'open' | 'defaultOpen' | 'onOpenChange'
> & {
    children?: ReactNode;
    icon?: ReactNode;
    // 3 for a section inside another, whose title sits a level down.
    headingLevel?: 2 | 3;
    description?: ReactNode;
    // At the header's end, before a collapsible section's toggle.
    actions?: ReactNode;
    // Under the content, such as the section's own save.
    footer?: ReactNode;
    variant?: SectionVariant;
    // On the inset surface, as a secondary card's.
    secondary?: boolean;
    // Sets the title beside the content once the section is wide enough for both.
    aside?: boolean;
    open?: boolean;
    defaultOpen?: boolean;
    onOpenChange?: (open: boolean) => void;
} & SectionTitle;

export function Section({
    title,
    icon,
    headingLevel = 2,
    description,
    actions,
    footer,
    variant = 'card',
    secondary = false,
    aside = false,
    collapsible = false,
    open,
    defaultOpen = true,
    onOpenChange,
    className,
    children,
    ...props
}: SectionProps) {
    const headingId = useId();
    const [opened, setOpened] = useState(defaultOpen);
    const expanded = !collapsible || (open ?? opened);
    const Heading = headingLevel === 3 ? 'h3' : 'h2';
    const header = (title || description || actions || collapsible) && (
        <div
            data-slot="section-header"
            className="flex min-w-0 flex-wrap items-start justify-between gap-x-4 gap-y-2 px-(--section-inset) pt-(--section-inset)"
        >
            <div className="min-w-0">
                {title && (
                    <Heading id={headingId} className="flex items-center gap-2 text-section-title">
                        {icon}
                        {title}
                    </Heading>
                )}
                {description && <p className="mt-0.5 text-sm text-muted-foreground">{description}</p>}
            </div>
            {(actions || collapsible) && (
                <div className="flex shrink-0 items-center gap-2">
                    {actions}
                    {collapsible && (
                        <CollapsibleTrigger
                            render={
                                <Button
                                    type="button"
                                    variant="ghost"
                                    size="icon-sm"
                                    className={cn('relative hit-area', disclosureToggle)}
                                    aria-labelledby={headingId}
                                />
                            }
                        >
                            <ChevronDownIcon
                                aria-hidden="true"
                                className={cn('transition-transform', expanded && 'rotate-180')}
                            />
                        </CollapsibleTrigger>
                    )}
                </div>
            )}
        </div>
    );
    const content = (
        <CollapsibleContent keepMounted className="min-w-0">
            <SectionBody>{children}</SectionBody>
            {footer && (
                <div className="flex flex-wrap items-center gap-2 px-(--section-inset) pb-(--section-inset)">
                    {footer}
                </div>
            )}
        </CollapsibleContent>
    );
    return (
        <Collapsible
            role={title ? 'group' : undefined}
            aria-labelledby={title ? headingId : undefined}
            {...props}
            open={expanded}
            onOpenChange={(next) => {
                setOpened(next);
                onOpenChange?.(next);
            }}
            data-halogen-section=""
            data-halogen-state={expanded ? 'expanded' : 'collapsed'}
            data-variant={variant === 'card' ? undefined : variant}
            className={cn('section-card', secondary && variant !== 'flat' && 'bg-inset!', className)}
        >
            {aside ? (
                <div className="section-aside">
                    {header}
                    {content}
                </div>
            ) : (
                <>
                    {header}
                    {content}
                </>
            )}
        </Collapsible>
    );
}

// A card's body, which lays out what it holds by the card's own width.
export function SectionBody({ children }: { children: ReactNode }) {
    return (
        <div data-slot="section-body" className="@container min-w-0 p-(--section-inset)">
            {children}
        </div>
    );
}
