// @vitest-environment jsdom
import { http, HttpResponseError } from '@inertiajs/core';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { endSession } from './session-ended';
import {
    createUploadQueue,
    holdFileFocus,
    storedFileName,
    uploadError,
    uploadFile,
    acceptedTypes,
    uploadTarget,
} from './upload';

vi.mock('./session-ended', () => ({ endSession: vi.fn() }));

afterEach(() => {
    vi.restoreAllMocks();
    vi.mocked(endSession).mockClear();
});

describe('uploadFile', () => {
    it('names what the upload is for', async () => {
        const request = vi.fn(async () => ({ status: 200, data: '{"token":"t-1"}', headers: {} }));
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        const file = new File(['deck'], 'talk.pdf', { type: 'application/pdf' });
        const token = await uploadFile({
            panelPath: '/admin',
            target: { resource: 'meetups', record: '7', action: 'upload-slides' },
            field: 'slides',
            file,
        });
        expect(token).toBe('t-1');
        const [{ url, data }] = request.mock.calls[0] as unknown as [{ url: string; data: FormData }];
        expect(url).toBe('/admin/uploads?resource=meetups&record=7&action=upload-slides&field=slides');
        expect(Object.fromEntries(data.entries())).toEqual({ file: expect.any(File) });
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
        const [{ url, data }] = request.mock.calls[0] as unknown as [{ url: string; data: FormData }];
        expect(url).toBe('/admin/uploads?page=profile&field=avatar');
        expect([...data.keys()]).toEqual(['file']);
    });

    it('tells that the session has ended, and still fails', async () => {
        const answers = [401, 403].map(
            (status) => new HttpResponseError('Failed', { status, data: '{"message":"No."}', headers: {} }),
        );
        const request = vi.fn(async () => Promise.reject(answers.shift()));
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        const upload = () =>
            uploadFile({
                panelPath: '/admin',
                target: { page: 'profile' },
                field: 'avatar',
                file: new File([], 'me.png'),
            });
        await expect(upload()).rejects.toBeInstanceOf(HttpResponseError);
        expect(endSession).toHaveBeenCalledTimes(1);
        await expect(upload()).rejects.toBeInstanceOf(HttpResponseError);
        expect(endSession).toHaveBeenCalledTimes(1);
    });
});

describe('uploadError', () => {
    it("reads the file's first error, or else the refusal's message", () => {
        const answer = (status: number, body: unknown) =>
            new HttpResponseError('Failed', { status, data: JSON.stringify(body), headers: {} });
        expect(
            uploadError(answer(422, { message: 'Too big.', errors: { file: ['The cover may be 2 MB at most.'] } })),
        ).toBe('The cover may be 2 MB at most.');
        expect(uploadError(answer(403, { message: "You can't change the cover" }))).toBe("You can't change the cover");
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

it("gives the focus that a field's files take away to the next Remove, the one before it, or the browse button", () => {
    const remove = (name: string) => `<li><button id="${name}" data-file-remove></button></li>`;
    document.body.innerHTML = `<div data-slot="field">${remove('a')}${remove('b')}${remove('c')}<button id="cover"></button></div>`;
    const without = (id: string) => {
        const button = document.getElementById(id)!;
        button.focus();
        const giveBack = holdFileFocus('cover');
        (button.closest('li') ?? button).remove();
        giveBack();
        return document.activeElement!.id;
    };
    expect(without('b')).toBe('c');
    expect(without('c')).toBe('a');
    expect(without('cover')).toBe('a');
    document.querySelector('[data-slot=field]')!.insertAdjacentHTML('beforeend', '<button id="cover"></button>');
    expect(without('a')).toBe('cover');
});

it('gives the focus that the image editor takes away to the field that opened it', () => {
    document.body.innerHTML = `
        <div data-slot="field"><label data-field-control="cover"></label><button id="cover"></button></div>
        <div role="dialog"><button id="crop"></button></div>`;
    document.getElementById('crop')!.focus();
    const giveBack = holdFileFocus('cover');
    document.querySelector('[role=dialog]')!.remove();
    giveBack();
    expect(document.activeElement!.id).toBe('cover');
});

it("names what an action's files upload for: its owner, and the record that it runs on", () => {
    expect(uploadTarget({ page: 'settings' }, 'import', '1')).toEqual({ page: 'settings', action: 'import' });
    expect(uploadTarget({ resource: 'posts' }, 'attach', undefined)).toEqual({ resource: 'posts', action: 'attach' });
    expect(uploadTarget({ resource: 'posts' }, 'attach', '1')).toEqual({
        resource: 'posts',
        action: 'attach',
        record: '1',
    });
});

it('accepts MIME types, and extensions with or without their dot', () => {
    expect(acceptedTypes(['image/png', '.csv', 'pdf'], false)).toBe('image/png,.csv,.pdf');
    expect(acceptedTypes([], true)).toBe('image/*');
    expect(acceptedTypes([], false)).toBeUndefined();
});
