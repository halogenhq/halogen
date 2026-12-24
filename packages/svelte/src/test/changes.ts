let observer: MutationObserver | undefined;

// Follows what changes in the page's rows and in the selection's bar.
export function followChanges() {
    observer = new MutationObserver(() => {});
    observer.observe(document.body, { subtree: true, childList: true, characterData: true, attributes: true });
}

export const stopChanges = () => observer?.disconnect();

// The cells, the rows and the bar that changed since it was last asked, each once.
export function takeChanges() {
    const names = observer!.takeRecords().flatMap(({ target }) => nameOf(target) ?? []);
    return [...new Set(names)].sort();
}

function nameOf(node: Node): string | undefined {
    const element = node instanceof Element ? node : node.parentElement;
    if (element?.closest('[role="region"]')) return 'bar';
    const row = element?.closest('tbody > tr, li');
    if (!row) return undefined;
    const place = [...row.parentElement!.children].indexOf(row) + 1;
    const cell = element!.closest('[data-column]')?.getAttribute('data-column');
    return cell ? `cell ${place} ${cell}` : `row ${place}`;
}
