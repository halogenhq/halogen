// Whether an optional prop is done loading: the page has it, or its load failed and the page rescued it. The server
// leaves `rescuedProps` out when it rescued none.
/** @internal */
export function hasLoadedProp(page: { props: object; rescuedProps?: readonly string[] }, prop: string): boolean {
    return (page.props as Record<string, unknown>)[prop] !== undefined || !!page.rescuedProps?.includes(prop);
}
