import type { RelationManagerProp } from './contract.gen';

// The page prop that holds the relation's table.
export function managerProp(name: string): RelationManagerProp {
    return `relationManager:${name}`;
}
