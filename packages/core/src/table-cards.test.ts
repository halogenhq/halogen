import { describe, expect, it } from 'vitest';
import type { Column, ResourceRecord } from './contract.gen';
import { cardPlaces } from './table-cards';

const column = (name: string, card?: string) =>
    ({ component: 'TextColumn', name, label: name, ...(card && { card }) }) as unknown as Column;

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
