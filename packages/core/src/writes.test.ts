// @vitest-environment jsdom
import { http, HttpNetworkError } from '@inertiajs/core';
import { describe, expect, it } from 'vitest';
import { afterRequests, afterWrites, isRequesting, isWriting, withRecordPatch } from './writes';

function fire(name: 'start' | 'finish', method: string) {
    document.dispatchEvent(new CustomEvent(`inertia:${name}`, { detail: { visit: { method } } }));
}

describe('isWriting', () => {
    it('holds while a visit that writes is in flight, and ignores reads', () => {
        expect(isWriting()).toBe(false);
        fire('start', 'get');
        expect(isWriting()).toBe(false);
        fire('start', 'patch');
        fire('start', 'post');
        fire('finish', 'patch');
        expect(isWriting()).toBe(true);
        fire('finish', 'post');
        fire('finish', 'get');
        expect(isWriting()).toBe(false);
    });
});

describe('isRequesting', () => {
    it('holds while any visit or request of the http client is in flight', async () => {
        expect(isRequesting()).toBe(false);
        fire('start', 'get');
        expect(isRequesting(), 'a visit counts as it starts, before its request goes out').toBe(true);
        await http.processRequest({ method: 'get', url: '/admin' });
        fire('finish', 'get');
        expect(isRequesting(), 'its request still runs').toBe(true);
        await http.processResponse({ status: 200, data: '{}', headers: {} });
        expect(isRequesting()).toBe(false);
        await http.processRequest({ method: 'post', url: '/admin/posts/form-state' });
        expect(isRequesting()).toBe(true);
        await http.processError(new HttpNetworkError('Network error', '/admin/posts/form-state'));
        expect(isRequesting()).toBe(false);
    });
});

describe('afterWrites', () => {
    it('resolves at once without a write, and otherwise once the last write finishes', async () => {
        await expect(afterWrites()).resolves.toBeUndefined();
        fire('start', 'post');
        fire('start', 'put');
        let resolved = false;
        const waiting = afterWrites().then(() => (resolved = true));
        fire('finish', 'post');
        await Promise.resolve();
        expect(resolved).toBe(false);
        fire('finish', 'put');
        await waiting;
        expect(resolved).toBe(true);
    });
});

describe('afterRequests', () => {
    it('resolves at once without a request, and otherwise once the last request finishes', async () => {
        await expect(afterRequests()).resolves.toBeUndefined();
        fire('start', 'get');
        let resolved = false;
        const waiting = afterRequests().then(() => (resolved = true));
        await Promise.resolve();
        expect(resolved).toBe(false);
        fire('finish', 'get');
        await waiting;
        expect(resolved).toBe(true);
    });
});

describe('withRecordPatch', () => {
    it('changes the one record whose key matches, and keeps the page', () => {
        const records = {
            data: [
                { id: 1, status: 'pending' },
                { id: 2, status: 'pending' },
            ],
            total: 2,
        };
        const changed = withRecordPatch(records, 'id', '2', { status: 'approved' });
        expect(changed).toEqual({
            data: [
                { id: 1, status: 'pending' },
                { id: 2, status: 'approved' },
            ],
            total: 2,
        });
        expect(changed.data[0]).toBe(records.data[0]);
        expect(records.data[1].status).toBe('pending');
    });
});
