import { describe, expect, it, vi } from 'vitest';
import {
    contextOffers,
    isSharedByDefault,
    offerContext,
    sharedFormValues,
    subscribeToContextOffers,
    suggestEdits,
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

    it("give a call's suggestions once, to the form of their record alone", () => {
        const form = (key: number) => ({
            type: 'form' as const,
            label: 'This form',
            read: () => ({ type: 'form' as const, resource: 'posts', key, values: {} }),
            suggest: vi.fn(),
        });
        const [mine, other] = [form(12), form(14)];
        const withdraw = [offerContext(mine), offerContext(other)];
        const suggestions = [{ field: 'title', label: 'Title', value: 'Rust in production' }];
        suggestEdits('call-1', { resource: 'posts', key: '12', suggestions });
        suggestEdits('call-1', { resource: 'posts', key: '12', suggestions });
        suggestEdits('call-2', { resource: 'comments', key: '12', suggestions });
        expect(mine.suggest).toHaveBeenCalledOnce();
        expect(mine.suggest).toHaveBeenCalledWith(suggestions);
        expect(other.suggest).not.toHaveBeenCalled();
        for (const stop of withdraw) stop();
    });
});
