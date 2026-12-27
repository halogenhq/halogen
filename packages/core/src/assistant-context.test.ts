import { describe, expect, it, vi } from 'vitest';
import {
    contextOffers,
    isShared,
    draftQuestion,
    offerContext,
    shareContext,
    sharedFormValues,
    sharedPlace,
    subscribeToContextOffers,
    suggestEdits,
    takeQuestions,
} from './assistant-context';
import type { FormField } from './components';

describe("where a message finds a page's resource", () => {
    it('is its slug, with the key of the parent that the page of a nested one names', () => {
        expect(sharedPlace({ slug: 'posts', openToAi: true })).toEqual({ resource: 'posts' });
        expect(sharedPlace({ slug: 'website/tags', openToAi: true })).toEqual({ resource: 'website/tags' });
        expect(sharedPlace({ slug: 'meetups/a%2Fb/agenda-items', openToAi: true })).toEqual({
            resource: 'agenda-items',
            parent: 'a/b',
        });
    });

    it("is nowhere for a resource that isn't open to the assistant", () => {
        expect(sharedPlace({ slug: 'posts' })).toBeUndefined();
    });
});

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
        expect([record, form].map(isShared)).toEqual([true, false]);
    });

    it("keep the user's choice for one form while it shows, never for the next form, nor the same one after a visit", () => {
        const form = (key?: number) => ({
            type: 'form' as const,
            resource: 'posts',
            ...(key !== undefined && { key }),
            label: 'This form',
            read: () => undefined,
        });
        const [first, second] = [form(12), form(14)];
        const withdraw = offerContext(first);
        shareContext(first, true);
        expect(isShared(first)).toBe(true);
        expect(contextOffers()).toEqual([first]);
        // A visit takes the first form's offer away and brings the next one's, under the same label.
        withdraw();
        const next = offerContext(second);
        expect(isShared(second)).toBe(false);
        next();
        const back = offerContext(first);
        expect(isShared(first)).toBe(false);
        back();
    });

    it("keep the user's choice while another offer of the same form takes the place of the first", () => {
        const offer = () => ({
            type: 'selection' as const,
            resource: 'posts',
            label: 'Selected Posts',
            read: () => undefined,
        });
        const [before, after] = [offer(), offer()];
        const withdraw = offerContext(before);
        shareContext(before, true);
        const kept = offerContext(after);
        withdraw();
        expect(isShared(after)).toBe(true);
        kept();
        expect(isShared(offer())).toBe(false);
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

    it('hands a question to the composer, also to one that comes after it', () => {
        const [first, second] = [vi.fn(), vi.fn()];
        draftQuestion('Is it ready?');
        const leave = takeQuestions(first);
        expect(first).toHaveBeenCalledExactlyOnceWith('Is it ready?');
        draftQuestion('And the cover?');
        expect(first).toHaveBeenLastCalledWith('And the cover?');
        leave();
        const stop = takeQuestions(second);
        expect(second).not.toHaveBeenCalled();
        stop();
    });
});
