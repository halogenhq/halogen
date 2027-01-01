import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import {
    canShow,
    expiresSoon,
    fileKind,
    imageAlt,
    imagesOf,
    isExpired,
    isFileDetails,
    refreshDelay,
    zoomBy,
} from './files';

const MINUTE = 60_000;

describe('a stored file', () => {
    beforeEach(() => {
        vi.useFakeTimers({ now: 1_000 * MINUTE });
    });
    afterEach(() => {
        vi.useRealTimers();
    });

    const expiring = (minutes: number) => ({ name: 'talk.mp4', expiresAt: (1_000 + minutes) * 60 });

    it('shows only what the server gave a viewer and a safe URL', () => {
        const url = '/admin/uploads/pdf?file=a';
        expect(canShow({ name: 'a.pdf', viewer: 'pdf', url })).toBe(true);
        expect(canShow({ name: 'a.pdf', url })).toBe(false);
        expect(canShow({ name: 'a.pdf', viewer: 'pdf' })).toBe(false);
        expect(canShow({ name: 'a.pdf', viewer: 'pdf', url: 'javascript:alert(1)' })).toBe(false);
        expect(canShow({ name: 'a.pdf', viewer: 'pdf', url: 'data:text/html,a' })).toBe(false);
        expect(canShow({ name: 'a.png', viewer: 'image', url: 'data:text/html,a' })).toBe(false);
        expect(canShow({ name: 'a.png', viewer: 'image', url: 'data:image/png;base64,a' })).toBe(true);
    });

    it('tells its details from a plain URL', () => {
        expect(isFileDetails({ name: 'a.png' })).toBe(true);
        expect(['/a.png', null, 3, {}, []].some(isFileDetails)).toBe(false);
    });

    it('reads as an image by its URL, its own name or both', () => {
        const hall = { name: 'Main hall', url: '/hall.png' };
        expect(imagesOf(['/a.png', '', null, hall, { name: 'plan.pdf', caption: 'By Ada' }])).toEqual([
            { url: '/a.png' },
            hall,
            { name: 'plan.pdf', url: undefined, caption: 'By Ada' },
        ]);
        const opened = { ...hall, type: 'image/png', viewer: 'image', expiresAt: 1 };
        expect(imagesOf(opened)).toEqual([{ url: '/hall.png', file: opened }]);
        expect([imageAlt({ alt: 'Photo' }, 'Main hall'), imageAlt({ alt: 'Photo' }), imageAlt({})]).toEqual([
            'Main hall',
            'Photo',
            '',
        ]);
        expect(imageAlt({ alt: 'Photo', decorative: true }, 'Main hall')).toBe('');
    });

    it("reads its kind from the server's type, and from its name only without one", () => {
        expect(fileKind({ name: 'a.exe', type: 'application/pdf' })).toBe('PDF');
        expect(fileKind({ name: 'a', type: 'audio/mpeg' })).toBe('MP3');
        expect(fileKind({ name: 'a', type: 'image/webp' })).toBe('WEBP');
        expect(fileKind({ name: 'Notes.docx' })).toBe('DOCX');
        expect(fileKind({ name: 'archive.tar.gz' })).toBe('GZ');
        expect(['README', '.env', 'a.', 'v1.release notes'].map((name) => fileKind({ name }))).toEqual([
            null,
            null,
            null,
            null,
        ]);
    });

    it('refreshes its links five minutes before they expire, and rests after a refresh', () => {
        expect(isExpired(expiring(1))).toBe(false);
        expect(isExpired(expiring(0))).toBe(true);
        expect(expiresSoon(expiring(5))).toBe(true);
        expect(expiresSoon(expiring(6))).toBe(false);
        expect(expiresSoon({ name: 'a.png' })).toBe(false);
        expect(refreshDelay(undefined, false)).toBeNull();
        expect(refreshDelay(expiring(30).expiresAt, false)).toBe(25 * MINUTE);
        expect(refreshDelay(expiring(-60).expiresAt, false)).toBe(0);
        expect(refreshDelay(expiring(-60).expiresAt, true)).toBe(10 * MINUTE);
        expect(refreshDelay(4102444800, false)).toBe(2 ** 31 - 1);
    });

    it('zooms by its levels and stops at both ends', () => {
        expect([zoomBy(1, 1), zoomBy(3, 1), zoomBy(4, 1)]).toEqual([1.5, 4, 4]);
        expect([zoomBy(4, -1), zoomBy(1.5, -1), zoomBy(1, -1)]).toEqual([3, 1, 1]);
    });
});
