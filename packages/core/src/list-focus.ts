// What names a list's table and takes the focus that no row is left to take: a tree's own element, since a `treegrid`
// holds nothing but rows.
export const LIST_NAME = 'caption, [role="treegrid"]';

// The focus's place in a list: its name, or in cards, which have none, a control of the card of `key` or of the
// first. An empty list on a phone has only its empty state's control, or none, where the page's heading takes it.
export function focusList(list: HTMLElement | null | undefined, key?: string): void {
    const cards = [...(list?.querySelectorAll<HTMLElement>('[data-record-row]') ?? [])];
    const card = cards.find((card) => card.getAttribute('data-record-row') === key) ?? cards[0];
    const place =
        list?.querySelector<HTMLElement>(LIST_NAME) ??
        (card?.hasAttribute('tabindex') ? card : (card ?? list)?.querySelector<HTMLElement>('button, a[href]')) ??
        document.querySelector<HTMLElement>('h1[tabindex]');
    place?.focus();
}

// The next item's button that `selector` finds, or the one before it, takes the focus of one that leaves with its item.
export function focusNeighbour(leaving: HTMLElement, selector: string): boolean {
    const item = leaving.closest('li');
    const next =
        item?.nextElementSibling?.querySelector<HTMLElement>(selector) ??
        item?.previousElementSibling?.querySelector<HTMLElement>(selector);
    next?.focus();
    return !!next;
}

// From the input of a column's cell to the next record's that the user may change, or with `-1` to the one's before it,
// with its text selected, as Tab selects it.
export function focusCellBeside(input: HTMLElement, step: 1 | -1): boolean {
    const list = input.closest('[data-halogen-table]');
    const columnOf = (within: Element) => within.closest('[data-column]')?.getAttribute('data-column');
    const column = columnOf(input);
    const inputs = [
        ...(list?.querySelectorAll<HTMLInputElement>('[data-record-row] [data-column] input:enabled') ?? []),
    ].filter((other) => columnOf(other) === column && other.closest('[data-halogen-table]') === list);
    const next = inputs[inputs.indexOf(input as HTMLInputElement) + step];
    next?.focus();
    next?.select();
    return !!next;
}

// As the list's tools come with its first record and go with its last, one of them, or the empty state's button, may
// take the focus of `held` away with it.
export function takeBackFocus(list: HTMLElement | null | undefined, held: EventTarget | null): void {
    if (held instanceof HTMLElement && !held.isConnected && document.activeElement === document.body) focusList(list);
}

// The next filter's chip, or the one before it, takes the focus of the one that goes with its `remove` button, and the
// list the last one's.
export function passChipFocus(remove: HTMLElement): void {
    if (!focusNeighbour(remove, '[data-filter-chip-remove]'))
        focusList(remove.closest<HTMLElement>('[data-halogen-table]'));
}
