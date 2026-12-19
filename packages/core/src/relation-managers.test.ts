import { describe, expect, it } from 'vitest';
import { managerProp } from './relation-managers';

describe('managerProp', () => {
    it("names the page prop that holds the relation's table", () => {
        expect(managerProp('comments')).toBe('relationManager:comments');
        expect(managerProp('agendaItems')).toBe('relationManager:agendaItems');
    });
});
