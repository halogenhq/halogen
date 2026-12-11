import { afterEach, describe, expect, it, vi } from 'vitest';
import { centeredCrop, prepareImage, preparesImages } from './image';
import type { FileUpload } from './contract.gen';

const cropImage = vi.hoisted(() =>
    vi.fn(async (source: File) => new File(['cropped'], source.name, { type: 'image/png' })),
);
vi.mock('@ui-sdk/core/image', () => ({ cropImage }));

function field(props: Partial<FileUpload>): FileUpload {
    return { name: 'cover', label: 'Cover', ...props } as FileUpload;
}

afterEach(() => {
    vi.unstubAllGlobals();
    cropImage.mockClear();
});

describe('centeredCrop', () => {
    it('takes the largest region of the ratio about the middle', () => {
        expect(centeredCrop(4000, 3000, { width: 1, height: 1 })).toEqual({ x: 500, y: 0, width: 3000, height: 3000 });
        expect(centeredCrop(1000, 1000, { width: 16, height: 9 })).toEqual({ x: 0, y: 218, width: 1000, height: 563 });
    });
});

describe('prepareImage', () => {
    function stubBitmap(width: number, height: number) {
        vi.stubGlobal(
            'createImageBitmap',
            vi.fn(async () => ({ width, height, close: () => {} })),
        );
    }

    it('crops an avatar square about its middle and scales it down', async () => {
        stubBitmap(4000, 3000);
        const photo = new File(['jpeg'], 'me.jpg', { type: 'image/jpeg' });
        const avatar = field({
            image: true,
            automaticallyCropTo: { width: 1, height: 1 },
            automaticallyResizeToWidth: 500,
        });
        await prepareImage(photo, avatar);
        expect(cropImage).toHaveBeenCalledWith(
            photo,
            { x: 500, y: 0, width: 3000, height: 3000 },
            { type: 'image/jpeg', quality: 0.92, width: 500, shape: undefined },
        );
    });

    it("writes the editor's crop, round in a PNG for a circle", async () => {
        stubBitmap(800, 600);
        const photo = new File(['webp'], 'me.webp', { type: 'image/webp' });
        const crop = { x: 10, y: 20, width: 300, height: 300, rotation: 90 as const };
        await prepareImage(photo, field({ image: true, imageEditor: true, circleCropper: true }), crop);
        expect(cropImage).toHaveBeenCalledWith(photo, crop, {
            type: 'image/png',
            quality: undefined,
            width: undefined,
            shape: 'circle',
        });
    });

    it('turns an image upright whose size the server checks, and leaves other files alone', async () => {
        stubBitmap(1600, 900);
        const cover = field({ image: true, imageDimensions: { minWidth: 1200 } });
        expect(preparesImages(cover)).toBe(true);
        const photo = new File(['png'], 'cover.png', { type: 'image/png' });
        await prepareImage(photo, cover);
        expect(cropImage).toHaveBeenCalledWith(photo, { x: 0, y: 0, width: 1600, height: 900 }, expect.anything());

        const gif = new File(['gif'], 'cover.gif', { type: 'image/gif' });
        await expect(prepareImage(gif, cover)).resolves.toBe(gif);
        const deck = new File(['pdf'], 'talk.pdf', { type: 'application/pdf' });
        await expect(prepareImage(deck, field({ image: false }))).resolves.toBe(deck);
        const plain = new File(['png'], 'photo.png', { type: 'image/png' });
        await expect(prepareImage(plain, field({ image: true }))).resolves.toBe(plain);
        expect(cropImage).toHaveBeenCalledTimes(1);
    });
});
