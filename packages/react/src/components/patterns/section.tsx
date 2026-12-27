import { ChevronDownIcon } from 'lucide-react';
import { createContext, use, useId, useState, type ComponentProps, type ReactNode } from 'react';
import { Button } from '@/components/patterns/button';
import {
    Card,
    CardAction,
    CardContent,
    CardDescription,
    CardFooter,
    CardHeader,
    CardTitle,
} from '@/components/ui/card';
import { Collapsible, CollapsibleContent, CollapsibleTrigger } from '@/components/ui/collapsible';
import { cn } from '@/lib/cn';

// Whether a card around the sections, as a form's own, already draws their surface. `beside` where the
// sections' titles stand beside it.
export const InCard = createContext<boolean | 'beside'>(false);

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
    // At the header's end, before a collapsible section's toggle, or under its title where the two have no room.
    actions?: ReactNode;
    // Under the content, such as the section's own save.
    footer?: ReactNode;
    variant?: SectionVariant;
    // On the inset surface, as a secondary card's.
    secondary?: boolean;
    // Sets the title on the page, beside the card once the section is wide enough for both and over it before. In a card,
    // or `flat`, the title sits beside the content.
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
    const inCard = use(InCard);
    const onPage = aside && !inCard && variant !== 'flat';
    const beside = inCard === 'beside';
    // A section that folds keeps its title in the card, which has nothing else to show while it is closed.
    const besideHeader = beside && (collapsible ? '@3xl:col-start-2' : 'px-0');
    const [opened, setOpened] = useState(defaultOpen);
    const expanded = !collapsible || (open ?? opened);
    const Heading = headingLevel === 3 ? 'h3' : 'h2';
    const header = (title || description || actions || collapsible) && (
        <CardHeader className={cn('gap-y-0', onPage && 'px-0 @3xl:pt-4', besideHeader)}>
            <div
                className={cn(
                    'flex min-w-0 flex-wrap justify-between gap-x-4 gap-y-2',
                    description ? 'items-start' : 'items-center self-center',
                )}
            >
                <div className="flex min-w-0 flex-col gap-1">
                    {title && (
                        <CardTitle
                            className={cn('font-semibold', variant !== 'flat' && 'group-data-[size=sm]/card:text-base')}
                        >
                            <Heading id={headingId} className="flex items-center gap-2 [&_svg]:size-4 [&_svg]:shrink-0">
                                {icon}
                                {title}
                            </Heading>
                        </CardTitle>
                    )}
                    {description && <CardDescription>{description}</CardDescription>}
                </div>
                {actions && <div className="flex shrink-0 items-center gap-2">{actions}</div>}
            </div>
            {collapsible && (
                <CardAction className={cn('row-span-1', description ? '-mt-0.75' : 'self-center')}>
                    <CollapsibleTrigger
                        render={<Button type="button" variant="ghost" size="icon-sm" aria-labelledby={headingId} />}
                    >
                        <ChevronDownIcon
                            aria-hidden="true"
                            className={cn('transition-transform', expanded && 'rotate-180')}
                        />
                    </CollapsibleTrigger>
                </CardAction>
            )}
        </CardHeader>
    );
    const card = (content: ReactNode) => (
        <SectionCard variant={variant} className={cn(secondary && 'bg-muted')} footer={expanded ? footer : undefined}>
            {content}
        </SectionCard>
    );
    const body = (
        <CollapsibleContent keepMounted className={cn('min-w-0', beside && '@3xl:col-start-2')}>
            {onPage ? card(<SectionBody>{children}</SectionBody>) : <SectionBody>{children}</SectionBody>}
        </CollapsibleContent>
    );
    const parts = (
        <>
            {header}
            {body}
        </>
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
            className={cn('@container min-w-0', className)}
        >
            {beside ? (
                <div className="grid gap-x-6 gap-y-4 text-sm [--card-spacing:0px] @3xl:grid-cols-[minmax(12rem,1fr)_minmax(0,48rem)] @3xl:[--card-spacing:--spacing(4)]">
                    {parts}
                    {footer && expanded && (
                        <div className="flex flex-wrap items-center gap-2 px-(--card-spacing) @3xl:col-start-2">
                            {footer}
                        </div>
                    )}
                </div>
            ) : onPage ? (
                <div className="grid gap-x-6 gap-y-3 @3xl:grid-cols-[minmax(12rem,1fr)_minmax(0,48rem)]">{parts}</div>
            ) : (
                card(
                    aside ? (
                        <div className="grid gap-4 @3xl:grid-cols-[minmax(12rem,1fr)_minmax(0,2fr)]">{parts}</div>
                    ) : (
                        parts
                    ),
                )
            )}
        </Collapsible>
    );
}

// The column of an aside section's card, for what follows one in a form's field group, such as its actions. A bar that
// sticks needs the tall form as its parent, so it takes the column's width and place rather than a grid's.
export const ASIDE_COLUMN = '@3xl/field-group:ms-auto @3xl/field-group:w-[min(48rem,calc(100%-13.5rem))]';

// The same column of a form's card whose titles stand beside it, with the card's inset once they do.
export const CARD_COLUMN = `${ASIDE_COLUMN} @3xl/field-group:px-(--card-spacing)`;

// The registry's card, or the content alone in a `flat` section and inside a card, whose surface and inset it keeps. Its
// overflow shows, since a rich editor's toolbar inside it sticks to the window. A footer in a card inside this one
// would take this one's bottom inset, so it keeps its own.
export function SectionCard({
    variant = 'card',
    footer,
    className,
    children,
}: {
    variant?: SectionVariant;
    footer?: ReactNode;
    className?: string;
    children: ReactNode;
}) {
    if (use(InCard) || variant === 'flat') {
        return (
            <div className="flex min-w-0 flex-col gap-4 text-sm [--card-spacing:0px]">
                {children}
                {footer && <div className="flex flex-wrap items-center gap-2">{footer}</div>}
            </div>
        );
    }
    return (
        <Card
            data-halogen-card=""
            size={variant === 'compact' ? 'sm' : 'default'}
            className={cn('overflow-visible', !footer && 'has-data-[slot=card-footer]:pb-(--card-spacing)', className)}
        >
            {children}
            {footer && <CardFooter className="flex-wrap gap-2">{footer}</CardFooter>}
        </Card>
    );
}

// A card's body, which lays out what it holds by the card's own width. The cards inside it draw themselves.
export function SectionBody({ fills = false, children }: { fills?: boolean; children: ReactNode }) {
    // As high as a card that its row stretches, which centres an empty state.
    const filling = fills && 'flex flex-1 flex-col';
    return (
        <CardContent className={cn('min-w-0', filling)}>
            <InCard value={false}>
                <div className={cn('@container min-w-0', filling)}>{children}</div>
            </InCard>
        </CardContent>
    );
}
