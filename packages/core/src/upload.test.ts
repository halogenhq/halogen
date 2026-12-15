// @vitest-environment jsdom
import { http, HttpResponseError } from '@inertiajs/core';
import { afterEach, beforeAll, describe, expect, it, vi } from 'vitest';
import { createUploadQueue, storedFileName, uploadError, uploadFile } from './upload';
import { trackRequests } from './writes';

beforeAll(() => {
    trackRequests();
});

function fire(name: 'start' | 'finish', method: string) {
    document.dispatchEvent(new CustomEvent(`inertia:${name}`, { detail: { visit: { method } } }));
}

afterEach(() => {
    vi.restoreAllMocks();
});

describe('uploadFile', () => {
    it('names what the upload is for, and waits for a save in flight', async () => {
        const request = vi.fn(async () => ({ status: 200, data: '{"token":"t-1"}', headers: {} }));
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        fire('start', 'patch');
        const file = new File(['deck'], 'talk.pdf', { type: 'application/pdf' });
        const token = uploadFile({
            panelPath: '/admin',
            target: { resource: 'meetups', record: '7', action: 'upload-slides' },
            field: 'slides',
            file,
        });
        await Promise.resolve();
        expect(request, 'the save goes first').not.toHaveBeenCalled();
        fire('finish', 'patch');
        await expect(token).resolves.toBe('t-1');
        const [{ url, data }] = request.mock.calls[0] as unknown as [{ url: string; data: FormData }];
        expect(url).toBe('/admin/uploads');
        expect(Object.fromEntries(data.entries())).toEqual({
            resource: 'meetups',
            record: '7',
            action: 'upload-slides',
            field: 'slides',
            file: expect.any(File),
        });
    });

    it("sends a page's target without a resource", async () => {
        const request = vi.fn(async () => ({ status: 200, data: '{"token":"t-2"}', headers: {} }));
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        await uploadFile({
            panelPath: '/admin',
            target: { page: 'profile' },
            field: 'avatar',
            file: new File([], 'me.png'),
        });
        const [{ data }] = request.mock.calls[0] as unknown as [{ data: FormData }];
        expect([...data.keys()]).toEqual(['page', 'field', 'file']);
    });
});

describe('uploadError', () => {
    it("reads the file's first error, or else the refusal's message", () => {
        const answer = (status: number, body: unknown) =>
            new HttpResponseError('Failed', { status, data: JSON.stringify(body), headers: {} });
        expect(
            uploadError(answer(422, { message: 'Too big.', errors: { file: ['The cover may be 2 MB at most.'] } })),
        ).toBe('The cover may be 2 MB at most.');
        expect(uploadError(answer(403, { message: 'You may not change the cover.' }))).toBe(
            'You may not change the cover.',
        );
        expect(uploadError(new Error('offline'))).toBeUndefined();
    });
});

describe('storedFileName', () => {
    it("reads a list's names by path, or one file's name", () => {
        const names = { 'slides/a.pdf': 'Intro.pdf' };
        expect(storedFileName(names, 'slides/a.pdf')).toBe('Intro.pdf');
        expect(storedFileName(names, 'slides/b.pdf')).toBeUndefined();
        expect(storedFileName('Talk.pdf', 'slides/a.pdf')).toBe('Talk.pdf');
        expect(storedFileName(null, 'slides/a.pdf')).toBeUndefined();
        expect(storedFileName(['Intro.pdf'], 'slides/a.pdf')).toBeUndefined();
    });
});

describe('createUploadQueue', () => {
    it('runs at most its limit at once, and the others in turn', async () => {
        const run = createUploadQueue(2);
        let running = 0;
        let most = 0;
        const started: number[] = [];
        const finishers: (() => void)[] = [];
        const tasks = [0, 1, 2, 3].map((index) =>
            run(
                () =>
                    new Promise<number>((resolve) => {
                        started.push(index);
                        running += 1;
                        most = Math.max(most, running);
                        finishers[index] = () => {
                            running -= 1;
                            resolve(index);
                        };
                    }),
            ),
        );
        await Promise.resolve();
        expect(started).toEqual([0, 1]);
        finishers[1]();
        await tasks[1];
        await Promise.resolve();
        expect(started).toEqual([0, 1, 2]);
        finishers[0]();
        finishers[2]();
        await Promise.all([tasks[0], tasks[2]]);
        await Promise.resolve();
        finishers[3]();
        await expect(Promise.all(tasks)).resolves.toEqual([0, 1, 2, 3]);
        expect(most).toBe(2);
    });

    it('hands on its place when a task fails', async () => {
        const run = createUploadQueue(1);
        const failed = run(() => Promise.reject(new Error('rejected')));
        const next = run(async () => 'next');
        await expect(failed).rejects.toThrow('rejected');
        await expect(next).resolves.toBe('next');
    });
});
