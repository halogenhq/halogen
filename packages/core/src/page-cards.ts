import { isBuiltin, isLayout, isRelated, shownComponents } from './components';
import type { Component, Operation } from './contract.gen';

// `framed` marks a component that draws its own card; the others share one.
export type PageCard = { framed: boolean; components: Component[] };

// So that nothing stands loose on the page: each component that draws its own card stands alone, and each run of the
// components between them shares one. A flex or a group stands alone when every component in it does, as a main column
// of sections beside an aside, but not a related record's, whose sections are drawn flat.
export function pageCards(components: Component[], operation: Operation): PageCard[] {
    const cards: PageCard[] = [];
    for (const component of shownComponents(components, operation)) {
        const framed = isFramed(component, operation);
        const last = cards.at(-1);
        if (last && !framed && !last.framed) last.components.push(component);
        else cards.push({ framed, components: [component] });
    }
    return cards;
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
