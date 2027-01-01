// @vitest-environment jsdom
import { router, type ReloadOptions } from '@inertiajs/core';
import { afterEach, describe, expect, it, vi } from 'vitest';
import type { FileDetails } from './contract.gen';
import { followDownloads, followFiles } from './action-downloads';
import { afterVisits } from './writes';

const assign = vi.fn();
const reload = vi.spyOn(router, 'reload').mockImplementation(() => {});
let stop = () => {};

// Whether the browser goes to `path` by itself.
const answer = (path: string, versionChange = false) => {
    const url = new URL(path, window.location.href);
    const event = new CustomEvent('inertia:location', { detail: { url, versionChange }, cancelable: true });
    document.dispatchEvent(event);
    return !event.defaultPrevented;
};

afterEach(() => {
    stop();
    vi.unstubAllGlobals();
    vi.clearAllMocks();
});

it("shows what a bulk download's run left out before the browser fetches its file", () => {
    stop = followDownloads();
    vi.stubGlobal('window', { ...window, location: { href: window.location.href, assign } });
    expect(answer('/admin/posts/bulk-actions/downloads/a1?signature=2')).toBe(false);
    expect(assign).not.toHaveBeenCalled();
    const visit = reload.mock.lastCall?.[0] as ReloadOptions | undefined;
    expect(visit?.only).toEqual(['errors']);
    expect(visit?.headers).toEqual({ 'X-Halogen-Save-Session': 'true' });
    void visit?.onFinish?.({} as never);
    expect(assign.mock.lastCall?.map(String)).toEqual([
        'http://localhost:3000/admin/posts/bulk-actions/downloads/a1?signature=2',
    ]);
});

it('leaves any other address to the browser', () => {
    stop = followDownloads();
    expect(answer('/admin/posts/7/action-downloads/a1')).toBe(true);
    expect(answer('/admin/posts/actions/downloads/a1')).toBe(true);
    expect(answer('/admin/posts/bulk-actions/downloads/a1', true)).toBe(true);
    expect(reload).not.toHaveBeenCalled();
});

describe('the file that a run kept', () => {
    const open = vi.fn();
    const sheet: FileDetails = {
        name: 'fees.pdf',
        type: 'application/pdf',
        viewer: 'pdf',
        url: '/admin/uploads/pdf?file=a',
        downloadUrl: '/storage/fees.pdf?signature=a',
    };
    const flash = (file: FileDetails) => {
        document.dispatchEvent(new CustomEvent('inertia:flash', { detail: { flash: { file } } }));
        return afterVisits();
    };

    it('opens over the page where the browser can show it', async () => {
        stop = followFiles(open);
        vi.stubGlobal('window', { ...window, location: { href: window.location.href, assign } });
        await flash(sheet);
        expect(open).toHaveBeenCalledExactlyOnceWith(sheet);
        expect(assign).not.toHaveBeenCalled();
    });

    it('downloads where it has no viewer, and never follows a script', async () => {
        stop = followFiles(open);
        vi.stubGlobal('window', { ...window, location: { href: window.location.href, assign } });
        await flash({ name: 'fees.csv', downloadUrl: '/storage/fees.csv?signature=a' });
        expect(assign).toHaveBeenCalledExactlyOnceWith('/storage/fees.csv?signature=a');
        await flash({ ...sheet, url: 'javascript:alert(1)', downloadUrl: 'javascript:alert(1)' });
        await flash({ name: 'gone.csv' });
        expect(assign).toHaveBeenCalledOnce();
        expect(open).not.toHaveBeenCalled();
    });
});
