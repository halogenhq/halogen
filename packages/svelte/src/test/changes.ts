let observer: MutationObserver | undefined;
let seen: MutationRecord[] = [];

// Follows what changes in the page's rows and in the selection's bar.
export function followChanges() {
    observer = new MutationObserver((records) => void seen.push(...records));
    observer.observe(document.body, { subtree: true, childList: true, characterData: true, attributeOldValue: true });
}

export function stopChanges() {
    observer?.disconnect();
    seen = [];
}

// The cells, the rows and the bar that changed since it was last asked, each once.
export function takeChanges() {
    const records = [...seen, ...observer!.takeRecords()].filter(isChange);
    seen = [];
    const names = records.flatMap(({ target }) => nameOf(target) ?? []);
    return [...new Set(names)].sort();
}

// An attribute that is written again as it was changes nothing, as the address of an Inertia link.
const isChange = ({ type, target, attributeName, oldValue }: MutationRecord) =>
    type !== 'attributes' || (target as Element).getAttribute(attributeName!) !== oldValue;

function nameOf(node: Node): string | undefined {
    const element = node instanceof Element ? node : node.parentElement;
    if (element?.closest('[role="region"]')) return 'bar';
    const row = element?.closest('tbody > tr, li');
    if (!row) return undefined;
    const place = [...row.parentElement!.children].indexOf(row) + 1;
    const cell = element!.closest('[data-column]')?.getAttribute('data-column');
    return cell ? `cell ${place} ${cell}` : `row ${place}`;
}
