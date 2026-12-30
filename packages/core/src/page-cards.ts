/** @module @internal */

import { isBuiltin, isLayout, isRelated, placement, shownComponents } from './components';
import type {
    ColumnSpan,
    Component,
    DateTimePicker,
    Form,
    Operation,
    Resource,
    ResourcesViewProps,
    ResponsiveColumnSpan,
    ResponsiveCount,
    Width,
} from './contract.gen';

// `framed` marks a component that draws its own card; the others share one. One that `fills` takes the page's width, and
// the others keep a form's.
export type PageCard = { framed: boolean; fills: boolean; components: Component[] };

// So that nothing stands loose on the page: each component that draws its own card stands alone, and each run of the
// components between them shares one. A flex or a group stands alone when every component in it does, as a main column
// of sections beside an aside, but not a related record's, whose sections are drawn flat.
export function pageCards(components: Component[], operation: Operation): PageCard[] {
    const cards: Omit<PageCard, 'fills'>[] = [];
    for (const component of shownComponents(components, operation)) {
        const framed = isFramed(component, operation);
        const last = cards.at(-1);
        if (last && !framed && !last.framed) last.components.push(component);
        else cards.push({ framed, components: [component] });
    }
    const aside =
        holdsAside(components, operation) || cards.some(({ framed, components }) => framed && spans(components[0]));
    return cards.map((card) => ({
        ...card,
        fills: aside || card.components.every((child) => isWide(child, operation)),
    }));
}

// The width of a card that doesn't fill the page. A form's own `maxWidth` lifts it.
export const CARD_WIDTH = 'max-w-[var(--form-width,48rem)]';

// What stands under the cards ends where the widest does.
export function cardsWidth(components: Component[], operation: Operation): string | undefined {
    return pageCards(components, operation).some((card) => card.fills) ? undefined : CARD_WIDTH;
}

// Whether the form is one card, whose footer can hold the form's buttons. A section beside its title draws none around
// both, the tabs' own card has no place for them, and a table of contents stands outside the card.
export function isOneCard(form: Form, operation: Operation): boolean {
    const [card, ...others] = pageCards(form.components, operation);
    if (!card || others.length > 0 || form.tableOfContents) return false;
    const [first] = card.components;
    return !card.framed || (isBuiltin(first) && first.component === 'Section' && !first.aside);
}

// Whether the card is a section's own.
export function isSectionCard({ components: [component] }: PageCard): boolean {
    return isBuiltin(component) && component.component === 'Section';
}

// Whether the sections of a form in one card can have their titles beside it. A section that shares its row leaves its title
// in the card.
export function hasTitlesBeside(components: Component[], operation: Operation): boolean {
    const cards = pageCards(components, operation);
    return (
        cards.some(isSectionCard) && !cards.some(({ framed, components: [component] }) => framed && spans(component))
    );
}

// The width that a page takes from its form, so that its header ends where the form does, unless something `beside` the
// form has a use for the rest of the page.
export function formPageWidth(form: Form, operation: Operation, beside: unknown[]): Width | undefined {
    if (form.tableOfContents || beside.some((part) => (Array.isArray(part) ? part.length > 0 : part))) return undefined;
    if (form.maxWidth) return form.maxWidth;
    return cardsWidth(form.components, operation) ? '3xl' : undefined;
}

// A View page's. The infolist stands in the form's place, so its facts keep the width of the page that edits them, and so
// do the activity and the AI access under them.
export function viewPageWidth({
    resource: { form, infolist },
    relationManagers,
    headerWidgets,
    footerWidgets,
    subNavigation,
}: Pick<ResourcesViewProps, 'relationManagers' | 'headerWidgets' | 'footerWidgets' | 'subNavigation'> & {
    resource: Pick<Resource, 'form' | 'infolist'>;
}): Width | undefined {
    if (infolist && !cardsWidth(infolist.components, 'view')) return undefined;
    const shown = infolist ? { ...form, components: infolist.components } : form;
    return formPageWidth(shown, 'view', [relationManagers, headerWidgets, footerWidgets, subNavigation]);
}

// Cards beside each other, or a section's title beside its fields, share the page's width.
function holdsAside(components: Component[], operation: Operation): boolean {
    return shownComponents(components, operation).some((component) => {
        if (!isBuiltin(component) || !isLayout(component) || isRelated(component)) return false;
        const children = shownComponents(component.children, operation);
        switch (component.component) {
            case 'Section':
                return !!component.aside;
            case 'Flex':
            case 'Grid':
            case 'Group':
                if (children.length > 1 && children.every((child) => isFramed(child, operation)) && isRow(component))
                    return true;
                return holdsAside(children, operation);
            case 'Tabs':
            case 'Tab':
            case 'Wizard':
            case 'Step':
                return holdsAside(children, operation);
            default:
                return false;
        }
    });
}

function isRow(component: { component: string; columns?: ResponsiveCount }) {
    return component.component === 'Flex' || Object.values(component.columns ?? {}).some((count) => count > 1);
}

function spans(component: Component) {
    const place = isBuiltin(component) ? placement(component) : component;
    const span = 'columnSpan' in place ? (place.columnSpan as ResponsiveColumnSpan | ColumnSpan | null) : null;
    return span != null && Object.values(typeof span === 'object' ? span : { span }).some((size) => size !== 'full');
}

// Lists of items and editors gain from every pixel, where a line of text or a choice doesn't.
function isWide(component: Component, operation: Operation): boolean {
    if (!isBuiltin(component)) return false;
    if (isLayout(component) && !isRelated(component)) {
        const children = shownComponents(component.children, operation);
        return children.length > 0 && children.every((child) => isWide(child, operation));
    }
    return WIDE.has(component.component);
}

const WIDE = new Set([
    'Repeater',
    'Builder',
    'RichEditor',
    'MarkdownEditor',
    'CodeEditor',
    'RepeatableEntry',
    'CodeEntry',
]);

// The growing column beside a side column that keeps its width, when the two are all that the page shows.
export function mainColumn(components: Component[], operation: Operation): Component | undefined {
    const [row, ...others] = shownComponents(components, operation);
    if (!row || others.length > 0 || !isBuiltin(row) || row.component !== 'Flex') return undefined;
    const children = shownComponents(row.children, operation);
    const keepsWidth = (child: Component) => 'grow' in child && child.grow === false;
    return children.some(keepsWidth) ? children.find((child) => !keepsWidth(child)) : undefined;
}

// How many items a section lists when a list without a label of its own is all that it shows, once they have loaded.
export function listCount(components: Component[], values: Record<string, unknown>): number | undefined {
    const [list, ...others] = shownComponents(components, 'view');
    if (!list || others.length > 0 || !isBuiltin(list)) return undefined;
    if (list.component !== 'RepeatableEntry' || !list.hiddenLabel) return undefined;
    const items = values[list.name];
    return Array.isArray(items) && items.length > 0 ? items.length : undefined;
}

function isFramed(component: Component, operation: Operation): boolean {
    if (isBuiltin(component) && component.component === 'AiAccess') return true;
    if (!isBuiltin(component) || !isLayout(component)) return false;
    switch (component.component) {
        case 'Section':
            return true;
        case 'Tabs':
            return component.contained ?? true;
        case 'Flex':
        case 'Group': {
            if (isRelated(component)) return false;
            const children = shownComponents(component.children, operation);
            return children.length > 0 && children.every((child) => isFramed(child, operation));
        }
        default:
            return false;
    }
}

// The date and time inputs of several fields in a grid that pick in one zone, which the grid then says once, after the last of them.
type SharedZone = { inputs: DateTimePicker[]; after: Component };

export function sharedZone(components: Component[], operation: Operation): SharedZone | undefined {
    const zoned = shownComponents(components, operation).flatMap((component) => {
        if (!isBuiltin(component)) return [];
        const inputs = component.component === 'DateRangePicker' ? component.children : [component];
        return inputs.filter(isZoned).map((input) => ({ input, component }));
    });
    const shared = zoned.filter(({ input }) => (input.timezone ?? null) === (zoned[0].input.timezone ?? null));
    if (new Set(shared.map(({ component }) => component)).size < 2) return undefined;
    return { inputs: shared.map(({ input }) => input), after: shared.at(-1)!.component };
}

function isZoned(component: Component): component is Extract<Component, { component: 'DateTimePicker' }> {
    return (
        isBuiltin(component) &&
        component.component === 'DateTimePicker' &&
        !component.withoutTime &&
        !component.withoutTimezone
    );
}

export { formWidth } from './form-width';
