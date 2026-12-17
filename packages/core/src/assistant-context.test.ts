import { describe, expect, it, vi } from 'vitest';
import {
    contextOffers,
    isSharedByDefault,
    offerContext,
    sharedFormValues,
    subscribeToContextOffers,
} from './assistant-context';
import type { FormField } from './components';

describe("a page's offers", () => {
    it('come and go with what the page shows, which the chips follow', () => {
        const listener = vi.fn();
        const stop = subscribeToContextOffers(listener);
        const record = { type: 'record' as const, label: 'Rust in production', read: () => undefined };
        const form = { type: 'form' as const, label: 'This form', read: () => undefined };
        const withdraw = offerContext(record);
        offerContext(form)();
        expect(contextOffers()).toEqual([record]);
        expect(contextOffers()).toBe(contextOffers());
        withdraw();
        expect(contextOffers()).toEqual([]);
        expect(listener).toHaveBeenCalledTimes(4);
        stop();
        expect([record, form].map(isSharedByDefault)).toEqual([true, false]);
    });

    it("share a form's values but a password and a file", () => {
        const fields = [
            { component: 'TextInput', name: 'title', label: 'Title' },
            { component: 'TextInput', name: 'secret', label: 'Secret', type: 'password' },
            { component: 'FileUpload', name: 'cover', label: 'Cover' },
        ] as FormField[];
        const values = { title: 'Rust', secret: 'hunter2', cover: 'upload-token', hidden: 'kept out' };
        expect(sharedFormValues(fields, values)).toEqual({ title: 'Rust' });
    });
});
