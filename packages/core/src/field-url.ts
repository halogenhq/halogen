// The query string of what a form asks the server for one of its fields. `record` is the route key of the record that the
// form edits, by which the server tells the edit page's field from the create page's, and `parent` the type that a
// polymorphic relation's record select asks for.
/** @internal */
export function fieldQuery(asked: { record?: string; parent?: string }): string {
    const query = new URLSearchParams(Object.entries(asked).filter(([, value]) => value !== undefined)).toString();
    return query === '' ? '' : `?${query}`;
}

// The URL of what a form asks the server for its field at `path`, such as the field's `options`.
/** @internal */
export function fieldUrl(optionsUrl: string, path: string, asked: string, record?: string): string {
    return `${optionsUrl}/fields/${encodeURIComponent(path)}/${asked}${fieldQuery({ record })}`;
}
