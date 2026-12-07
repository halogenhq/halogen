import { readStorage, writeStorage, type FormAction, type Section } from '@halogenhq/core';
import { cn } from 'cn';
import { ChevronDownIcon } from 'lucide-react';
import { useEffect, useId, useRef, useState, type ReactNode } from 'react';
import { flushSync } from 'react-dom';
import { ActionsRow } from '@/components/fields/form-actions';
import { Icon } from '@/components/icon';
import { sectionId } from '@/components/layouts/table-of-contents';
import { Button } from '@/components/ui/button';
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
import { useRememberedKey } from '@/hooks/use-query-key';
import { useTranslator } from '@/lib/i18n';

type Props = {
    component: Section;
    /** Whether one of the section's fields has an error, which expands a collapsed section. */
    invalid: boolean;
    /** Saves the section's fields alone, which its `saveSection` footer action does on an edit page. */
    onSave?: () => void;
    /** Whether a save runs, which disables the section's own. */
    saving?: boolean;
    /** Whether the section is inside another card, which then draws it flat, under a rule, rather than as a card. */
    nested?: boolean;
    /** Whether the section reaches the screen's edges below the `sm` breakpoint, as a page's form does. */
    fillsPage?: boolean;
    children: ReactNode;
};

/**
 * A card with the section's icon, heading, description and header actions above its components, and its footer
 * actions below them: tighter when `compact`, and on the inset surface when `secondary`. An `aside` section puts its
 * heading, description and header actions beside the card from the `md` breakpoint up, and above it below. Inside
 * another card a section is drawn flat, and on a page it reaches the screen's edges below `sm`. A collapsed section
 * keeps its components mounted, so that they still submit, and expands when one of them has an error or fails the
 * browser's validation. One that `persistCollapsed` opens as the user last left it.
 */
export function SectionLayout({ component, invalid, onSave, saving = false, nested, fillsPage, children }: Props) {
    const t = useTranslator();
    const { heading, description, collapsible, collapsed, aside } = component;
    const remembered = useRememberedKey(component.persistCollapsed ? `section:${sectionId(heading)}` : null);
    const [open, setOpen] = useState(() => {
        const stored = remembered && readStorage(remembered);
        return (stored ? stored === 'open' : !collapsed) || invalid;
    });
    const [wasInvalid, setWasInvalid] = useState(invalid);
    const root = useRef<HTMLDivElement>(null);
    const headingId = useId();

    if (invalid !== wasInvalid) {
        setWasInvalid(invalid);
        if (invalid) setOpen(true);
    }

    const toggle = (next: boolean) => {
        setOpen(next);
        if (remembered) writeStorage(remembered, next ? 'open' : 'collapsed');
    };

    useEffect(() => {
        const element = root.current;
        if (!element || !collapsible) return;
        // `invalid` doesn't bubble, so it is caught on the way down. Expanding at once lets the browser focus the
        // control it reports.
        const expand = () => flushSync(() => setOpen(true));
        element.addEventListener('invalid', expand, true);
        return () => element.removeEventListener('invalid', expand, true);
    }, [collapsible]);

    const formActions = (component.footerActions ?? []).filter(
        (action): action is FormAction => action !== 'saveSection',
    );
    const saves = !!onSave && !!component.footerActions?.includes('saveSection');
    const headerActions = !!component.headerActions?.length && <ActionsRow actions={component.headerActions} />;
    const header = (
        <CardHeader className={cn((nested || aside) && 'px-0')}>
            <CardTitle id={headingId} role="heading" aria-level={nested ? 3 : 2} className="flex items-center gap-2">
                {component.icon && <Icon name={component.icon} aria-hidden="true" className="size-4 shrink-0" />}
                {heading}
            </CardTitle>
            {description && <CardDescription>{description}</CardDescription>}
            {(headerActions || collapsible) && (
                <CardAction className="flex items-center gap-2">
                    {headerActions}
                    {collapsible && (
                        <CollapsibleTrigger
                            render={<Button type="button" variant="ghost" size="icon-sm" aria-label={heading} />}
                        >
                            <ChevronDownIcon className={cn('transition-transform', open && 'rotate-180')} />
                        </CollapsibleTrigger>
                    )}
                </CardAction>
            )}
        </CardHeader>
    );
    const card = cn(
        'min-w-0',
        component.secondary && 'bg-inset',
        nested && 'rounded-none border-0 border-t bg-transparent pb-0 shadow-none',
        fillsPage && !nested && 'max-sm:-mx-6 max-sm:rounded-none max-sm:border-x-0',
    );
    const size = component.compact ? 'sm' : 'default';
    const content = (
        <CollapsibleContent keepMounted>
            <CardContent className={cn(nested && 'px-0')}>{children}</CardContent>
            {(saves || formActions.length > 0) && (
                <CardFooter className="mt-(--card-spacing) gap-2">
                    {saves && (
                        <Button type="button" variant="outline" disabled={saving} onClick={onSave}>
                            {t('forms.layouts.section.save')}
                        </Button>
                    )}
                    <ActionsRow actions={formActions} />
                </CardFooter>
            )}
        </CollapsibleContent>
    );

    if (aside) {
        return (
            <Collapsible
                ref={root}
                id={sectionId(heading)}
                open={open || !collapsible}
                onOpenChange={toggle}
                render={
                    <div
                        role="group"
                        aria-labelledby={headingId}
                        className="grid min-w-0 gap-4 @3xl:grid-cols-3 @3xl:items-start @3xl:gap-6"
                    />
                }
            >
                {header}
                <Card size={size} className={cn(card, '@3xl:col-span-2')}>
                    {content}
                </Card>
            </Collapsible>
        );
    }
    return (
        <Collapsible
            ref={root}
            id={sectionId(heading)}
            open={open || !collapsible}
            onOpenChange={toggle}
            render={<Card role="group" aria-labelledby={headingId} size={size} className={card} />}
        >
            {header}
            {content}
        </Collapsible>
    );
}
