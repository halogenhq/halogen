import type { Section } from '@halogenhq/core';
import { cn } from 'cn';
import { ChevronDownIcon } from 'lucide-react';
import { useEffect, useId, useRef, useState, type ReactNode } from 'react';
import { flushSync } from 'react-dom';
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
import { useTranslator } from '@/lib/i18n';

type Props = {
    component: Section;
    /** Whether one of the section's fields has an error, which expands a collapsed section. */
    invalid: boolean;
    /** Saves the section's fields alone, which its `saveSection` footer action does on an edit page. */
    onSave?: () => void;
    /** Whether a save runs, which disables the section's own. */
    saving?: boolean;
    children: ReactNode;
};

/**
 * A card with the section's heading and description above its components, and its footer actions below them. A
 * collapsed section keeps its components mounted, so that they still submit, and expands when one of them has an error
 * or fails the browser's validation.
 */
export function SectionLayout({ component, invalid, onSave, saving = false, children }: Props) {
    const t = useTranslator();
    const { heading, description, collapsible, collapsed } = component;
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

    return (
        <Collapsible
            ref={root}
            open={open || !collapsible}
            onOpenChange={setOpen}
            render={<Card role="group" aria-labelledby={headingId} />}
        >
            <CardHeader>
                <CardTitle id={headingId} role="heading" aria-level={2}>
                    {heading}
                </CardTitle>
                {description && <CardDescription>{description}</CardDescription>}
                {collapsible && (
                    <CardAction>
                        <CollapsibleTrigger
                            render={<Button type="button" variant="ghost" size="icon-sm" aria-label={heading} />}
                        >
                            <ChevronDownIcon className={cn('transition-transform', open && 'rotate-180')} />
                        </CollapsibleTrigger>
                    </CardAction>
                )}
            </CardHeader>
            <CollapsibleContent keepMounted>
                <CardContent>{children}</CardContent>
                {onSave && component.footerActions?.includes('saveSection') && (
                    <CardFooter className="mt-(--card-spacing)">
                        <Button type="button" variant="outline" disabled={saving} onClick={onSave}>
                            {t('forms.layouts.section.save')}
                        </Button>
                    </CardFooter>
                )}
            </CollapsibleContent>
        </Collapsible>
    );
}
