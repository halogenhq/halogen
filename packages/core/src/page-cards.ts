import { isBuiltin, isLayout, type AnyComponent } from './components';
import { shownComponents } from './form-store';
import type { Operation } from './contract.gen';

/** A run of a page's components: one that draws its own card, or components that share a card of their own. */
export type PageCard = { framed: boolean; components: AnyComponent[] };

/**
 * The components of a page's form or infolist, as `operation`'s page shows them, in cards: a section, tabs in their
 * container, the AI access card, and a flex or a group every component of which draws its own card, as a main column
 * of sections beside an aside, each stand alone, and each run of the components between them shares a card, so that
 * nothing stands loose on the page.
 */
export function pageCards(components: AnyComponent[], operation: Operation): PageCard[] {
    const cards: PageCard[] = [];
    for (const component of shownComponents(components, operation)) {
        const framed = isFramed(component, operation);
        const last = cards.at(-1);
        if (last && !framed && !last.framed) last.components.push(component);
        else cards.push({ framed, components: [component] });
    }
    return cards;
}

/** Whether `component` draws its own card on a page (see `pageCards`): a layout that is one, or the AI access card. */
function isFramed(component: AnyComponent, operation: Operation): boolean {
    if (isBuiltin(component) && component.component === 'AiAccess') return true;
    if (!isBuiltin(component) || !isLayout(component)) return false;
    switch (component.component) {
        case 'Section':
            return true;
        case 'Tabs':
            return component.contained ?? true;
        case 'Flex':
        case 'Group': {
            const children = shownComponents(component.children, operation);
            return children.length > 0 && children.every((child) => isFramed(child, operation));
        }
        default:
            return false;
    }
}
