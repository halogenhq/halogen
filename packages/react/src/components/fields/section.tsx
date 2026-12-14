import { readJson, writeJson, type EntryAction, type FormAction, type Section } from '@halogenhq/core';
import { ChevronDownIcon } from 'lucide-react';
import { Fragment, useEffect, useId, useRef, useState, type ReactNode } from 'react';
import { flushSync } from 'react-dom';
import { controlSurface, disclosureToggle } from '@/components/fields/control-state';
import { ActionsRow } from '@/components/fields/form-actions';
import { Icon } from '@/components/icon';
import { sectionId } from '@/components/layouts/table-of-contents';
import { Button } from '@/components/ui/button';
import { Collapsible, CollapsibleContent, CollapsibleTrigger } from '@/components/ui/collapsible';
import { useRememberedKey } from '@/hooks/use-query-key';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

type Props = {
    component: Section;
    /** Whether one of the section's fields has an error, which expands a collapsed section. */
    invalid: boolean;
    /** Saves the section's fields alone, which its `saveSection` footer action does on an edit page. */
    onSave?: () => void;
    /** Whether a save runs, which disables the section's own. */
    saving?: boolean;
    /** Whether the section is inside another card, which then draws it flat, its title one level down. */
    nested?: boolean;
    /** Renders a record action of an infolist section's header on the record, which only a record's View page runs. */
    renderRecordAction?: (action: EntryAction) => ReactNode;
    children: ReactNode;
};

/**
 * A section as the section pattern draws it: a card with the section's icon, heading, description and header actions
 * above its components, which lay out by the card's own width, and its footer actions below them. It is tighter when
 * `compact`, on the inset surface when `secondary`, and an `aside` section sets its heading beside its components once
 * the card is wide enough for both. Inside another card a section is drawn flat. A collapsed section keeps its
 * components mounted, so that they still submit, and expands when one of them has an error or fails the browser's
 * validation. One that `persistCollapsed` opens as the user last left it.
 */
export function SectionLayout({
    component,
    invalid,
    onSave,
    saving = false,
    nested,
    renderRecordAction,
    children,
}: Props) {
    const t = useTranslator();
    const { heading, description, collapsible, collapsed, aside } = component;
    const remembered = useRememberedKey(component.persistCollapsed ? `section:${sectionId(heading)}` : null);
    const [open, setOpen] = useState(() => {
        const stored = remembered && readJson(remembered, 'text');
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
        if (remembered) writeJson(remembered, next ? 'open' : 'collapsed', 'text');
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
    const headerActions = component.headerActions ?? [];
    const headerFormActions = headerActions.filter((action): action is FormAction => !('action' in action));
    const headerRecordActions = renderRecordAction
        ? headerActions.filter((action): action is EntryAction => 'action' in action)
        : [];
    const hasHeaderActions = headerFormActions.length > 0 || headerRecordActions.length > 0;
    const saves = !!onSave && !!component.footerActions?.includes('saveSection');
    const Heading = nested ? 'h3' : 'h2';
    const header = (
        <div className="section-header">
            <div className="min-w-0">
                <Heading id={headingId} className="section-title flex items-center gap-2">
                    {component.icon && <Icon name={component.icon} aria-hidden="true" className="size-4 shrink-0" />}
                    {heading}
                </Heading>
                {description && <p className="section-description">{description}</p>}
            </div>
            {(hasHeaderActions || collapsible) && (
                <div className="flex shrink-0 items-center gap-2">
                    {headerFormActions.length > 0 && <ActionsRow actions={headerFormActions} />}
                    {headerRecordActions.map((action) => (
                        <Fragment key={action.action.name}>{renderRecordAction?.(action)}</Fragment>
                    ))}
                    {collapsible && (
                        <CollapsibleTrigger
                            render={
                                <Button
                                    type="button"
                                    variant="ghost"
                                    size="icon-sm"
                                    className={cn('relative hit-area', disclosureToggle)}
                                    aria-label={heading}
                                />
                            }
                        >
                            <ChevronDownIcon className={cn('transition-transform', open && 'rotate-180')} />
                        </CollapsibleTrigger>
                    )}
                </div>
            )}
        </div>
    );
    const content = (
        <CollapsibleContent keepMounted className="min-w-0">
            <div className="section-body">{children}</div>
            {(saves || formActions.length > 0) && (
                <div className="flex flex-wrap items-center gap-2 px-(--section-inset) pb-(--section-inset)">
                    {saves && (
                        <Button
                            type="button"
                            variant="outline"
                            className={cn('h-control', controlSurface)}
                            disabled={saving}
                            onClick={onSave}
                        >
                            {t('forms.layouts.section.save')}
                        </Button>
                    )}
                    <ActionsRow actions={formActions} />
                </div>
            )}
        </CollapsibleContent>
    );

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
                    data-halogen-section=""
                    data-halogen-state={open || !collapsible ? 'expanded' : 'collapsed'}
                    data-variant={nested ? 'flat' : component.compact ? 'compact' : undefined}
                    // The inset surface over the card's own, which the pattern sets.
                    className={cn('section-card', component.secondary && !nested && 'bg-inset!')}
                />
            }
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
