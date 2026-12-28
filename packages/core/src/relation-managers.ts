// The page prop that holds the relation's table.
/** @internal */
export function managerProp(name: string): `relationManager:${string}` {
    return `relationManager:${name}`;
}
