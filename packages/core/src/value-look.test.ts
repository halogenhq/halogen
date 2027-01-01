import { expect, it } from 'vitest';
import type { EntryComponent } from './components';
import { isArticle } from './value-look';

it("reads a formatted text without a label as the card's own", () => {
    const entry = { component: 'TextEntry', name: 'body', label: 'Body', html: true, hiddenLabel: true };
    expect(isArticle(entry as EntryComponent)).toBe(true);
    expect(isArticle({ ...entry, hiddenLabel: false } as EntryComponent)).toBe(false);
    expect(isArticle({ ...entry, html: false } as EntryComponent)).toBe(false);
});
