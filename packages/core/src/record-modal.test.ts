import { describe, expect, it } from 'vitest';
import { recordModalUrl } from './record-modal';

describe('recordModalUrl', () => {
    it('opens the modal on a record, keeping the list query', () => {
        expect(recordModalUrl('/admin/tags?search=rust&create=1', 'a b')).toBe('/admin/tags?search=rust&edit=a+b');
    });

    it('opens the modal on a new record', () => {
        expect(recordModalUrl('/admin/tags?edit=4', null)).toBe('/admin/tags?create=1');
    });

    it('closes the modal, keeping the list query', () => {
        expect(recordModalUrl('/admin/tags?page=2&edit=4')).toBe('/admin/tags?page=2');
    });
});
