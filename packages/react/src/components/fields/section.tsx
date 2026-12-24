import { readJson, slug, writeJson, type EntryAction, type FormAction, type Section } from '@halogenhq/core';
import { Fragment, useEffect, useRef, useState, type ReactNode } from 'react';
import { flushSync } from 'react-dom';
import { ActionsRow } from '@/components/fields/form-actions';
import { Icon } from '@/components/icon';
import { StatusBadge } from '@/components/patterns/status-badge';
import { Section as SectionPattern } from '@/components/patterns/section';
import { Button } from '@/components/patterns/button';
import { useBrowserState } from '@/hooks/use-hydrated';
import { useRememberedKey } from '@/hooks/use-query-key';
import { useTranslator } from '@/lib/i18n';

// The anchor of a section, which the form's table of contents links to.
export function sectionId(heading: string) {
    return `section-${slug(heading)}`;
}

type Props = {
    component: Section;
    // Whether one of the section's fields has an error, which expands a collapsed section.
    invalid: boolean;
    // Saves the section's fields alone, which its `saveSection` footer action does on an edit page.
    onSave?: () => void;
    // Whether a save runs, which disables the section's own.
    saving?: boolean;
    // Whether the section is inside another card, which then draws it flat, its title one level down.
    nested?: boolean;
    // Renders a record action of an infolist section's header on the record, which only a record's View page runs.
    renderRecordAction?: (action: EntryAction) => ReactNode;
    // Of what the section lists, beside its heading.
    count?: number;
    children: ReactNode;
};

// A schema's section as the section pattern draws it. It opens as the user last left it when it keeps its state, and
// expands when one of its fields has an error or fails the browser's validation.
export function SectionLayout({
    component,
    invalid,
    onSave,
    saving = false,
    nested,
    renderRecordAction,
    count,
    children,
}: Props) {
    const t = useTranslator();
    const { heading, description, collapsible, collapsed } = component;
    const remembered = useRememberedKey(component.persistCollapsed ? `section:${sectionId(heading)}` : null);
    const [open, setOpen] = useBrowserState(
        () => !collapsed || invalid,
        () => {
            const stored = remembered && readJson(remembered, 'text');
            return (stored ? stored === 'open' : !collapsed) || invalid;
        },
    );
    const [wasInvalid, setWasInvalid] = useState(invalid);
    const root = useRef<HTMLDivElement>(null);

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
    }, [collapsible, setOpen]);

    const formActions = (component.footerActions ?? []).filter(
        (action): action is FormAction => action !== 'saveSection',
    );
    const headerActions = component.headerActions ?? [];
    const headerFormActions = headerActions.filter((action): action is FormAction => !('action' in action));
    const headerRecordActions = renderRecordAction
        ? headerActions.filter((action): action is EntryAction => 'action' in action)
        : [];
    const saves = !!onSave && !!component.footerActions?.includes('saveSection');

    return (
        <SectionPattern
            ref={root}
            id={sectionId(heading)}
            title={
                count === undefined ? (
                    heading
                ) : (
                    <>
                        {heading} <StatusBadge>{count}</StatusBadge>
                    </>
                )
            }
            icon={component.icon && <Icon name={component.icon} aria-hidden="true" className="size-4 shrink-0" />}
            headingLevel={nested ? 3 : 2}
            description={description}
            variant={nested ? 'flat' : component.compact ? 'compact' : 'card'}
            secondary={component.secondary}
            aside={component.aside}
            collapsible={collapsible}
            open={open}
            onOpenChange={toggle}
            actions={
                (headerFormActions.length > 0 || headerRecordActions.length > 0) && (
                    <>
                        {headerFormActions.length > 0 && <ActionsRow actions={headerFormActions} />}
                        {headerRecordActions.map((action) => (
                            <Fragment key={action.action.name}>{renderRecordAction?.(action)}</Fragment>
                        ))}
                    </>
                )
            }
            footer={
                (saves || formActions.length > 0) && (
                    <>
                        {saves && (
                            <Button type="button" variant="outline" disabled={saving} onClick={onSave}>
                                {t('forms.layouts.section.save')}
                            </Button>
                        )}
                        <ActionsRow actions={formActions} />
                    </>
                )
            }
        >
            {children}
        </SectionPattern>
    );
}
