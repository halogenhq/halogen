/** @module @internal */

// `@halogenhq/core/form-layout`: what a form's layouts show of its state: which of them hide, the headings of their
// sections and the counts of their tabs. Only the form's renderer imports it, so it is an entry of its own.
import {
    isBuiltin,
    isContent,
    isCustomField,
    isCustomLayout,
    isEntry,
    isLayout,
    isRelated,
    shownComponents,
    shownFields,
} from './components';
import type { ColumnSpan, Component, Operation, Tab } from './contract.gen';
import { fieldState, type Conditions } from './expr';
import type { FormStore } from './form-store';
import type { FormValues } from './form-values';
import type { PageCard } from './page-cards';

export { flexColumn, flexItem, flexRow } from './flex';

// A component with conditions, over the values that the form submits.
function isHiddenByConditions(component: Component, values: FormValues): boolean {
    return 'visibleWhen' in component || 'hiddenWhen' in component
        ? fieldState(component as Conditions, values).hidden
        : false;
}

// A layout every one of whose components hides is hidden too, and so is a row of actions none of which shows, so that
// neither leaves an empty row.
export function isHidden(component: Component, store: FormStore, operation: Operation): boolean {
    const { states, submitted } = store.getSnapshot();
    if (isCustomField(component)) return states.get(component.name)?.hidden ?? false;
    if (isBuiltin(component) && isRelated(component)) {
        return states.get(component.relationship.name)?.hidden ?? false;
    }
    if (isCustomLayout(component) || (isBuiltin(component) && isLayout(component))) {
        if (isHiddenByConditions(component, submitted)) return true;
        const children = shownComponents(component.children, operation);
        return component.children.length > 0 && children.every((child) => isHidden(child, store, operation));
    }
    if (!isBuiltin(component) || isEntry(component)) return false;
    if (isContent(component)) {
        if (component.component === 'Actions' && !component.actions.some((action) => store.actionState(action)))
            return true;
        return isHiddenByConditions(component, submitted);
    }
    if (component.component === 'Hidden') return true;
    return states.get(component.name)?.hidden ?? false;
}

export function isCardHidden({ components }: PageCard, store: FormStore, operation: Operation): boolean {
    return components.every((component) => isHidden(component, store, operation));
}

// In the form's order, inside layouts or not, but not those of a related record, whose form is its own.
export function sectionHeadings(components: Component[], store: FormStore, operation: Operation): string[] {
    return shownComponents(components, operation).flatMap((component) => {
        if (!isBuiltin(component) || !isLayout(component) || isRelated(component)) return [];
        if (isHidden(component, store, operation)) return [];
        const inner = sectionHeadings(component.children, store, operation);
        return component.component === 'Section' ? [component.heading, ...inner] : inner;
    });
}

// Whether a section titles any of the form, shown or not, so that the answer holds as the user fills it in.
export function hasSections(components: Component[], operation: Operation): boolean {
    return shownComponents(components, operation).some(
        (component) =>
            isBuiltin(component) &&
            isLayout(component) &&
            !isRelated(component) &&
            (component.component === 'Section' || hasSections(component.children, operation)),
    );
}

// What the links of a page of settings lead to. Two sections stand under each other without a need for them.
export function linkedHeadings(headings: (string | false | null | undefined)[]): string[] {
    const shown = headings.filter((heading): heading is string => !!heading);
    return shown.length > 2 ? shown : [];
}

// The relationship field that the tab's `badgeCount` names holds them, as the user picks them.
export function tabCount(tab: Tab, values: FormValues): number | undefined {
    if (!tab.badgeCount) return undefined;
    const value = values[tab.badgeCount];
    return Array.isArray(value) ? value.length : 0;
}

export function fieldNames(components: Component[], operation: Operation): string[] {
    return shownFields(components, operation).map(({ name }) => name);
}

// Whether a toggle spans its grid, where a section beside its title draws it as a row, its control at the end.
// `fallback` is the span of a component without its own.
export function isToggleRow(component: Component, fallback: ColumnSpan): boolean {
    if (!isBuiltin(component) || component.component !== 'Toggle' || component.inline === false) return false;
    const spans = Object.values(component.columnSpan ?? {});
    return spans.length > 0 ? spans.every((span) => span === 'full') : fallback === 'full';
}
