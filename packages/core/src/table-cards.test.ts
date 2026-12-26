import { describe, expect, it } from 'vitest';
import type { Column, ResourceRecord } from './contract.gen';
import { actsOnTitleLine, cardPlaces } from './table-cards';

const column = (name: string, card?: string, rest: object = {}) =>
    ({ component: 'TextColumn', name, label: name, ...(card && { card }), ...rest }) as unknown as Column;

describe('cardPlaces', () => {
    it('keeps every badge on the card: the first with a value at its end, and the others among its facts', () => {
        const columns = ['paid', 'state', 'priority', 'late'].map((name) => column(name, 'badge'));
        const record = { id: 1, title: 'Hello', state: 'open', priority: 'high' } as ResourceRecord;
        const places = cardPlaces([column('title'), ...columns, column('views', 'meta')], 'title', ['title'], {
            ...record,
            views: 3,
        });
        expect(places.badge?.name).toBe('state');
        expect(places.meta.map(({ name }) => name)).toEqual(['priority', 'views']);
    });

    it("keeps a later badge that holds the card's link", () => {
        const columns = [column('title', 'title'), column('state', 'badge'), column('priority', 'badge')];
        const record = { id: 1, title: 'Hello', state: 'open', priority: 'high' } as ResourceRecord;
        const { meta } = cardPlaces(columns, 'priority', ['priority'], record);
        expect(meta.map(({ name }) => name)).toEqual(['priority']);
    });
});

describe('actsOnTitleLine', () => {
    const acts = (columns: Column[], record = {}) =>
        actsOnTitleLine(
            cardPlaces(columns, 'name', [], { name: 'Rust', posts: 4, email: 'rust@example.com', ...record }),
        );

    it('puts the main action beside the menu where no line parts the title from the facts', () => {
        expect(acts([column('name'), column('posts', 'meta')])).toBe(true);
        expect(acts([column('name'), column('email', 'description')])).toBe(false);
    });

    it("counts the title's own description, on the records that have one", () => {
        const columns = [column('name', undefined, { description: 'email' })];
        expect(acts(columns)).toBe(false);
        expect(acts(columns, { email: null })).toBe(true);
    });
});
