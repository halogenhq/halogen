// @vitest-environment jsdom
import { HALOGEN_CHANGE, type HalogenFieldElement } from '@halogenhq/core';
import { fireEvent, screen, waitFor, within } from '@testing-library/dom';
import { afterEach, beforeAll, beforeEach, describe, expect, it, vi } from 'vitest';
import type { MediaUploadProps, MediaUploadValue } from '../resources/js/halogen/media-upload.schema';
import axe from 'axe-core';
import { hall, languages, logo, photos, programme, properties, stage, uploadField } from './fixtures';

type Upload = (
    file: File,
    options?: { signal?: AbortSignal; onProgress?: (progress: number) => void },
) => Promise<string>;
type Field = HalogenFieldElement<MediaUploadProps, MediaUploadValue> & {
    upload: Upload;
    updateComplete: Promise<boolean>;
};
type Options = Field['options'];

let changes: MediaUploadValue[];

beforeAll(async () => {
    await import('../src/media-upload.js');
    document.documentElement.lang = 'en';
    // jsdom has no object URLs.
    URL.createObjectURL = vi.fn(() => 'blob:media');
    URL.revokeObjectURL = vi.fn();
    // It opens no modal dialog either.
    HTMLDialogElement.prototype.showModal ??= function (this: HTMLDialogElement) {
        this.open = true;
    };
    HTMLDialogElement.prototype.close ??= function (this: HTMLDialogElement) {
        this.open = false;
        this.dispatchEvent(new Event('close'));
    };
});

beforeEach(() => {
    changes = [];
    document.addEventListener(HALOGEN_CHANGE, record);
});

afterEach(() => {
    document.removeEventListener(HALOGEN_CHANGE, record);
    document.body.replaceChildren();
});

function record(event: Event) {
    changes.push((event as CustomEvent<MediaUploadValue>).detail);
}

async function mount({
    value = photos,
    props = {},
    upload = vi.fn<Upload>(() => Promise.resolve('token-1')),
    options = { search: () => Promise.resolve([]), labels: () => Promise.resolve([]) },
}: {
    value?: MediaUploadValue | null;
    props?: Partial<MediaUploadProps>;
    upload?: Upload;
    options?: Options;
} = {}) {
    const label = document.body.appendChild(document.createElement('label'));
    label.htmlFor = 'photos';
    label.textContent = 'Photos';
    const field = document.createElement('media-library-upload') as Field;
    Object.assign(field, { ...uploadField(props), value, upload, options, controlId: 'photos', disabled: false });
    document.body.append(field);
    await field.updateComplete;
    return { field, upload, picker: screen.getByLabelText<HTMLInputElement>('Photos') };
}

function choose(picker: HTMLInputElement, ...files: File[]) {
    fireEvent.change(picker, { target: { files } });
}

function photo(name = 'crowd.jpg', bytes = 2048, type = 'image/jpeg') {
    return new File([new Uint8Array(bytes)], name, { type });
}

describe('MediaUpload', () => {
    it('puts the token of an upload in the list', async () => {
        const upload = vi.fn<Upload>(async (_file, options) => {
            options?.onProgress?.(50);
            return 'token-1';
        });
        const { picker } = await mount({ upload });

        choose(picker, photo());

        await waitFor(() => expect(changes.at(-1)).toEqual([stage, programme, { upload: 'token-1', name: 'crowd' }]));
        expect(upload).toHaveBeenCalledWith(expect.any(File), {
            signal: expect.any(AbortSignal),
            onProgress: expect.any(Function),
        });
        await waitFor(() => expect(screen.getByRole('status').textContent).toBe('crowd uploaded.'));
    });

    it("names a new media by its file's name without the extension", async () => {
        const upload = vi.fn<Upload>((file) => Promise.resolve(file.name));
        const { picker } = await mount({ value: [], upload });

        choose(picker, photo('lineup.v2.jpg'), photo('README', 10, ''), photo('.env', 10, ''));

        await waitFor(() =>
            expect(changes.at(-1)).toEqual([
                { upload: 'lineup.v2.jpg', name: 'lineup.v2' },
                { upload: 'README', name: 'README' },
                { upload: '.env', name: '.env' },
            ]),
        );
        const name = await screen.findByRole('textbox', { name: 'Name of lineup.v2.jpg' });
        expect(name).toHaveProperty('value', 'lineup.v2');
    });

    it('shows the progress of a file on its way', async () => {
        let progress: ((progress: number) => void) | undefined;
        const { picker } = await mount({
            upload: (_file, options) => {
                progress = options?.onProgress;
                return new Promise(() => {});
            },
        });

        choose(picker, photo());
        progress?.(40);

        const bar = await screen.findByRole('progressbar', { name: 'Uploading crowd' });
        expect((bar as HTMLProgressElement).value).toBe(40);
        expect(changes).toEqual([]);
    });

    it('never uploads a file over the largest size', async () => {
        const { picker, upload } = await mount({ props: { maxSize: 1 } });

        choose(picker, photo('poster.jpg', 2048));

        expect(upload).not.toHaveBeenCalled();
        expect((await screen.findByRole('alert')).textContent).toBe('The file is larger than 1 kB.');
        expect(changes).toEqual([]);
    });

    it('never uploads a type that the collection does not take', async () => {
        const { picker, upload } = await mount();

        choose(picker, photo('notes.txt', 10, 'text/plain'));

        expect(upload).not.toHaveBeenCalled();
        expect((await screen.findByRole('alert')).textContent).toBe("The collection doesn't take this type of file.");
    });

    it('never uploads past the most files, counting those that it keeps', async () => {
        const { picker, upload } = await mount({ props: { maxFiles: 3 } });

        choose(picker, photo('one.jpg'), photo('two.jpg'));

        expect(upload).toHaveBeenCalledTimes(1);
        expect((await screen.findByRole('alert')).textContent).toBe('The collection holds up to 3 files.');
    });

    it('shows the reason that the server gives for a refused upload', async () => {
        const { picker } = await mount({ upload: () => Promise.reject(new Error('The file must be an image.')) });

        choose(picker, photo());

        expect((await screen.findByRole('alert')).textContent).toBe('The file must be an image.');
        expect(changes).toEqual([]);
    });

    it('takes a new file in place of the one of a single file collection', async () => {
        const { picker } = await mount({ value: [stage], props: { maxFiles: 1 } });

        expect(picker.multiple).toBe(false);
        choose(picker, photo());

        expect(changes[0]).toEqual([]);
        await waitFor(() => expect(changes.at(-1)).toEqual([{ upload: 'token-1', name: 'crowd' }]));
    });

    it('reorders with the buttons, which keep the focus', async () => {
        await mount();

        const up = screen.getByRole('button', { name: 'Move programme.pdf up' });
        up.focus();
        fireEvent.click(up);

        expect(changes.at(-1)).toEqual([programme, stage]);
        await waitFor(() =>
            expect(document.activeElement).toBe(screen.getByRole('button', { name: 'Move programme.pdf down' })),
        );
        expect(screen.getByRole('status').textContent).toBe('programme.pdf moved to place 1 of 2.');
    });

    it('reorders by dragging', async () => {
        await mount();
        const [first, second] = screen.getAllByRole('listitem');

        fireEvent.pointerDown(first.querySelector('[aria-hidden]')!);
        const dataTransfer = { setData: vi.fn(), types: ['text/plain'], effectAllowed: '', dropEffect: '' };
        fireEvent.dragStart(first, { dataTransfer });
        fireEvent.dragOver(second, { dataTransfer });
        fireEvent.drop(second, { dataTransfer });
        fireEvent.dragEnd(first, { dataTransfer });

        expect(changes.at(-1)).toEqual([programme, stage]);
        await waitFor(() => expect(first.draggable).toBe(false));
    });

    it('takes files dropped on it', async () => {
        await mount();

        fireEvent.drop(screen.getByText('browse'), {
            dataTransfer: { files: [photo()], types: ['Files'] },
        });

        await waitFor(() => expect(changes.at(-1)).toContainEqual({ upload: 'token-1', name: 'crowd' }));
    });

    it('removes a media', async () => {
        await mount();

        fireEvent.click(screen.getByRole('button', { name: 'Remove stage.jpg' }));

        expect(changes.at(-1)).toEqual([programme]);
        await waitFor(() =>
            expect(document.activeElement).toBe(screen.getByRole('button', { name: 'Remove programme.pdf' })),
        );
    });

    it('stops an upload that is removed on its way', async () => {
        let signal: AbortSignal | undefined;
        const { picker } = await mount({
            upload: (_file, options) => {
                signal = options?.signal;
                return new Promise(() => {});
            },
        });
        choose(picker, photo());

        fireEvent.click(await screen.findByRole('button', { name: 'Remove crowd' }));

        expect(signal?.aborted).toBe(true);
        expect(changes).toEqual([]);
    });

    it('renames a media', async () => {
        await mount();

        fireEvent.input(screen.getByRole('textbox', { name: 'Name of stage.jpg' }), {
            target: { value: 'The stage' },
        });

        expect(changes.at(-1)).toEqual([{ ...stage, name: 'The stage' }, programme]);
    });

    it('keeps the focused input when its own value comes back', async () => {
        const { field } = await mount();
        const name = screen.getByRole('textbox', { name: 'Name of stage.jpg' });
        name.focus();

        fireEvent.input(name, { target: { value: 'The stage' } });
        field.value = structuredClone(changes.at(-1)!);
        await field.updateComplete;

        expect(document.activeElement).toBe(name);
        expect(screen.getByRole('textbox', { name: 'Name of stage.jpg' })).toBe(name);
    });

    it('draws another value, such as a reset', async () => {
        const { field } = await mount();

        field.value = [programme];
        await field.updateComplete;

        expect(screen.getAllByRole('listitem')).toHaveLength(1);
        expect(screen.queryByRole('textbox', { name: 'Name of stage.jpg' })).toBeNull();
    });

    it('keeps a crop on a new image', async () => {
        const { picker } = await mount({ value: [] });
        choose(picker, photo());
        await waitFor(() => expect(changes.at(-1)).toEqual([{ upload: 'token-1', name: 'crowd' }]));

        fireEvent.click(await screen.findByRole('button', { name: 'Crop crowd' }));
        const editor = await screen.findByRole('dialog', { name: 'Crop crowd' });
        await loadImage(editor, 1200, 800);
        for (const [side, value] of [
            ['Left', '100'],
            ['Top', '50'],
            ['Width', '800'],
            ['Height', '600'],
        ]) {
            fireEvent.input(within(editor).getByLabelText(side), { target: { value } });
        }
        fireEvent.click(within(editor).getByRole('button', { name: 'Apply' }));

        const crop = { x: 100, y: 50, width: 800, height: 600 };
        expect(changes.at(-1)).toEqual([{ upload: 'token-1', name: 'crowd', crop }]);
        await screen.findByText('Cropped');
        expect(screen.queryByRole('dialog')).toBeNull();
    });

    it('takes back a drag of the selection on Escape, and keeps the dialog', async () => {
        await mount();
        fireEvent.click(screen.getByRole('button', { name: 'Crop stage.jpg' }));
        const editor = await screen.findByRole('dialog', { name: 'Crop stage.jpg' });
        const image = await loadImage(editor, 1200, 800);
        vi.spyOn(image, 'getBoundingClientRect').mockReturnValue(new DOMRect(0, 0, 600, 400));
        const width = within(editor).getByLabelText<HTMLInputElement>('Width');
        const corner = editor.querySelector<HTMLElement>('[data-corner="se"]')!;
        corner.setPointerCapture = vi.fn();

        fireEvent.pointerDown(corner, { button: 0, clientX: 600, clientY: 400 });
        fireEvent.pointerMove(corner, { clientX: 500, clientY: 400 });
        await waitFor(() => expect(width.value).toBe('1000'));
        // The browser closes a dialog on an Escape that nobody cancels.
        expect(fireEvent.keyDown(editor, { key: 'Escape' })).toBe(false);
        await waitFor(() => expect(width.value).toBe('1200'));
        fireEvent.pointerMove(corner, { clientX: 400, clientY: 400 });
        expect(fireEvent.keyDown(editor, { key: 'Escape' })).toBe(true);
        expect(width.value).toBe('1200');
    });

    it('keeps a crop inside the image', async () => {
        await mount();

        fireEvent.click(screen.getByRole('button', { name: 'Crop stage.jpg' }));
        const editor = await screen.findByRole('dialog', { name: 'Crop stage.jpg' });
        await loadImage(editor, 1200, 800);
        fireEvent.input(within(editor).getByLabelText('Left'), { target: { value: '1000' } });
        fireEvent.input(within(editor).getByLabelText('Width'), { target: { value: '900' } });
        fireEvent.keyDown(within(editor).getByLabelText('Width'), { key: 'Enter' });

        expect(changes.at(-1)).toEqual([{ ...stage, crop: { x: 1000, y: 0, width: 200, height: 800 } }, programme]);
    });

    it('keeps the crop of a kept image as it renames it, and removes it', async () => {
        const crop = { x: 10, y: 0, width: 800, height: 600 };
        await mount({ value: [{ ...stage, crop }] });

        fireEvent.input(screen.getByRole('textbox', { name: 'Name of stage.jpg' }), { target: { value: 'Stage' } });
        expect(changes.at(-1)).toEqual([{ ...stage, name: 'Stage', crop }]);

        fireEvent.click(await screen.findByRole('button', { name: 'Crop Stage' }));
        const editor = await screen.findByRole('dialog', { name: 'Crop Stage' });
        fireEvent.click(within(editor).getByRole('button', { name: 'Remove the crop' }));
        expect(changes.at(-1)).toEqual([{ ...stage, name: 'Stage' }]);
    });

    it('crops a kept image from its original, which its preview may have cropped already', async () => {
        await mount({ props: { preview: 'thumb' } });

        fireEvent.click(screen.getByRole('button', { name: 'Crop stage.jpg' }));
        const editor = await screen.findByRole('dialog', { name: 'Crop stage.jpg' });

        expect(editor.querySelector('img')?.getAttribute('src')).toBe(stage.original);
    });

    it('crops no kept image without an original', async () => {
        await mount({ value: [{ ...stage, original: null }] });

        expect(screen.queryByRole('button', { name: 'Crop stage.jpg' })).toBeNull();
    });

    it.each(['Cancel', 'Close'])("leaves the crop as it was on the editor's %s", async (name) => {
        await mount();

        fireEvent.click(screen.getByRole('button', { name: 'Crop stage.jpg' }));
        const editor = await screen.findByRole('dialog', { name: 'Crop stage.jpg' });
        await loadImage(editor, 1200, 800);
        fireEvent.input(within(editor).getByLabelText('Left'), { target: { value: '100' } });
        fireEvent.click(within(editor).getByRole('button', { name }));

        await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
        expect(changes).toEqual([]);
    });

    it('honors disabled', async () => {
        const { field, picker, upload } = await mount();
        field.disabled = true;
        await field.updateComplete;

        choose(picker, photo());

        expect(picker.disabled).toBe(true);
        expect(upload).not.toHaveBeenCalled();
        expect(screen.getByRole('textbox', { name: 'Name of stage.jpg' })).toHaveProperty('disabled', true);
        expect(screen.getByRole('button', { name: 'Remove stage.jpg' })).toHaveProperty('disabled', true);
    });

    it('describes its control by the helper text and the largest size, and says when it is invalid', async () => {
        const { field, picker } = await mount();
        field.describedBy = 'photos-description';
        field.error = 'The meetup holds at most 12 photos.';
        await field.updateComplete;

        expect(picker.getAttribute('aria-describedby')).toBe('photos-description photos-limits');
        expect(document.getElementById('photos-limits')?.textContent?.trim()).toBe('Up to 10 MB each · up to 12 files');
        expect(picker.getAttribute('aria-invalid')).toBe('true');
        expect(picker.accept).toBe('image/jpeg,image/png,application/pdf');
    });

    it('connects again without a second control', async () => {
        const { field } = await mount();

        field.remove();
        document.body.append(field);
        await field.updateComplete;

        expect(field.querySelectorAll('input[type=file]')).toHaveLength(1);
        expect(screen.getAllByRole('listitem')).toHaveLength(2);
    });
});

// jsdom loads no image, so the test gives the editor's its size.
async function loadImage(editor: HTMLElement, width: number, height: number) {
    const image = editor.querySelector('img')!;
    Object.defineProperties(image, { naturalWidth: { value: width }, naturalHeight: { value: height } });
    fireEvent.load(image);
    await waitFor(() => expect(within(editor).getByLabelText<HTMLInputElement>('Left').disabled).toBe(false));
    return image;
}

describe('the window of existing files', () => {
    const search = vi.fn<Options['search']>();
    const labels = vi.fn<Options['labels']>();
    const options = { search, labels };

    beforeEach(() => {
        search.mockReset().mockResolvedValue([hall, logo]);
        labels.mockReset().mockResolvedValue([]);
    });

    async function open(name = 'Choose existing files') {
        fireEvent.click(screen.getByRole('button', { name }));
        const dialog = await screen.findByRole('dialog', { name });
        await within(dialog).findByText(/^(Files found|The newest)/);
        return within(dialog);
    }

    it('adds the chosen files, whose copies a save makes', async () => {
        await mount({ props: { existing: true }, options });
        const dialog = await open();
        expect(dialog.getByRole('status').textContent?.trim()).toBe('Files found: 2');
        expect(dialog.getByRole<HTMLButtonElement>('button', { name: 'Add' }).disabled).toBe(true);

        fireEvent.click(dialog.getByRole('checkbox', { name: 'Venue hall hall.jpg' }));
        fireEvent.click(dialog.getByRole('checkbox', { name: 'Logo logo.pdf' }));
        await dialog.findByText('Files found: 2 · Chosen: 2');
        fireEvent.click(dialog.getByRole('button', { name: 'Add' }));

        await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
        expect(changes).toEqual([
            [stage, programme, { existing: hall.value, name: 'Venue hall' }, { existing: logo.value, name: 'Logo' }],
        ]);
        expect(screen.getByRole('status').textContent).toBe('Venue hall added. Logo added.');
        const item = screen.getByRole('textbox', { name: 'Name of Venue hall' }).closest('li')!;
        expect(item.querySelector('img')?.src).toBe(hall.image);
        expect(item.textContent).toContain('hall.jpg');
    });

    it('searches as the user types, and keeps what they chose', async () => {
        await mount({ props: { existing: true }, options });
        const dialog = await open();
        fireEvent.click(dialog.getByRole('checkbox', { name: /^Venue hall/ }));
        search.mockResolvedValue([logo]);
        fireEvent.input(dialog.getByRole('textbox', { name: 'Search by name' }), {
            target: { value: ' lo ' },
        });
        await waitFor(() => expect(dialog.queryByRole('checkbox', { name: /^Venue hall/ })).toBeNull());
        expect(search.mock.calls).toEqual([[''], ['lo']]);
        await dialog.findByText('Files found: 1 · Chosen: 1');

        fireEvent.click(dialog.getByRole('button', { name: 'Add' }));
        expect(changes.at(-1)).toEqual([stage, programme, { existing: hall.value, name: 'Venue hall' }]);
    });

    it('says that none match, and that a search failed', async () => {
        await mount({ props: { existing: true }, options });
        const dialog = await open();
        search.mockResolvedValue([]);
        const input = dialog.getByRole('textbox', { name: 'Search by name' });
        fireEvent.input(input, { target: { value: 'x' } });
        await dialog.findByText('No files match.');
        search.mockRejectedValue(new Error('500'));
        fireEvent.input(input, { target: { value: 'xy' } });
        await waitFor(() => expect(dialog.getAllByText("The files couldn't be loaded.")).toHaveLength(2));
    });

    it('adds no more than the collection holds', async () => {
        await mount({ props: { existing: true, maxFiles: 3 }, options });
        const dialog = await open();
        const add = dialog.getByRole<HTMLButtonElement>('button', { name: 'Add' });
        fireEvent.click(dialog.getByRole('checkbox', { name: /^Venue hall/ }));
        await waitFor(() => expect(add.disabled).toBe(false));
        fireEvent.click(dialog.getByRole('checkbox', { name: /^Logo/ }));
        await dialog.findByText('Choose up to 1 file.');
        expect(add.disabled).toBe(true);
        fireEvent.click(dialog.getByRole('checkbox', { name: /^Logo/ }));
        await waitFor(() => expect(add.disabled).toBe(false));
        fireEvent.click(add);
        const remove = await screen.findByRole('button', { name: 'Remove Venue hall' });
        await waitFor(() => expect(document.activeElement).toBe(remove));
    });

    it('offers no window once the collection is full', async () => {
        await mount({ props: { existing: true, maxFiles: 2 }, options });
        const button = screen.getByRole<HTMLButtonElement>('button', { name: 'Choose existing files' });
        expect(button.disabled).toBe(true);
        fireEvent.click(screen.getByRole('button', { name: `Remove ${stage.name}` }));
        await waitFor(() => expect(button.disabled).toBe(false));
    });

    it('says that more match than it shows', async () => {
        search.mockResolvedValue(
            Array.from({ length: 51 }, (_, place) => ({ value: `photo-${place}`, label: `Photo ${place}` })),
        );
        await mount({ props: { existing: true }, options });
        const dialog = await open();
        expect(dialog.getAllByRole('checkbox')).toHaveLength(50);
        expect(dialog.getByRole('status').textContent?.trim()).toBe('The newest 50 files. Search for older ones.');
    });

    it('takes one file in place of the one of a single file collection', async () => {
        await mount({ value: [stage], props: { existing: true, maxFiles: 1 }, options });
        const dialog = await open();
        fireEvent.click(dialog.getByRole('radio', { name: /^Venue hall/ }));
        fireEvent.click(dialog.getByRole('radio', { name: /^Logo/ }));
        await dialog.findByText('Files found: 2 · Chosen: 1');
        fireEvent.click(dialog.getByRole('button', { name: 'Add' }));
        expect(changes).toEqual([[{ existing: logo.value, name: 'Logo' }]]);
    });

    it('offers no file that the collection holds already', async () => {
        await mount({
            value: [{ existing: hall.value, name: 'The hall' }],
            props: { existing: true },
            options: { search, labels: () => Promise.resolve([hall]) },
        });
        const dialog = await open();
        expect(dialog.getAllByRole('checkbox')).toHaveLength(1);
        expect(screen.getByText('hall.jpg')).toBeTruthy();
    });

    it("leaves the form its Enter, and the panel's dialog its Escape", async () => {
        const keys = vi.fn();
        await mount({ props: { existing: true }, options });
        document.addEventListener('keydown', keys);
        const dialog = await open();
        expect(fireEvent.keyDown(dialog.getByRole('textbox'), { key: 'Enter' })).toBe(false);
        fireEvent.keyDown(dialog.getByRole('textbox'), { key: 'Escape' });
        document.removeEventListener('keydown', keys);
        expect(keys).not.toHaveBeenCalled();
    });

    it('is accessible', async () => {
        await mount({ props: { existing: true }, options });
        await open();
        const { violations } = await axe.run(document.body, {
            rules: { 'color-contrast': { enabled: false }, region: { enabled: false } },
        });
        expect(violations).toEqual([]);
    });

    it('is there for those who may choose alone', async () => {
        await mount({ options });
        expect(screen.queryByRole('button', { name: 'Choose existing files' })).toBeNull();
    });
});

describe('the window of a media\'s texts', () => {
    const none = { alt: null, caption: null, credit: null };
    const crowd = { ...stage, uuid: '1b2f6c1e-6f0a-4d6e-9a43-2f1f3b0c5d12', name: 'crowd.jpg', fileName: 'crowd.jpg' };
    const value: MediaUploadValue = [
        { ...stage, properties: { ...none, credit: 'Lan Phan' }, decorative: false },
        { ...crowd, properties: none, decorative: false },
        { ...programme, properties: { caption: null, credit: null } },
    ];

    async function open(name: string) {
        fireEvent.click(screen.getByRole('button', { name: `Edit details of ${name}` }));
        return within(await screen.findByRole('dialog', { name: `Edit details of ${name}` }));
    }

    const type = (input: HTMLElement, text: string) => fireEvent.input(input, { target: { value: text } });

    it('gives the media their texts once it is done', async () => {
        await mount({ value, props: { properties } });
        const dialog = await open('stage.jpg');
        expect(dialog.getByRole('textbox', { name: 'Alternative text' })).toHaveProperty('value', '');
        type(dialog.getByRole('textbox', { name: 'Alternative text' }), 'A full hall');
        type(dialog.getByRole('textbox', { name: 'Credit' }), '');
        expect(changes).toEqual([]);

        fireEvent.click(dialog.getByRole('button', { name: 'Done' }));
        expect(changes).toEqual([
            [{ ...stage, properties: { ...none, alt: 'A full hall' }, decorative: false }, value[1], value[2]],
        ]);
        await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
    });

    it('drops them once it is cancelled', async () => {
        await mount({ value, props: { properties } });
        const dialog = await open('stage.jpg');
        type(dialog.getByRole('textbox', { name: 'Caption' }), 'The stage');
        fireEvent.click(dialog.getByRole('button', { name: 'Cancel' }));
        await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
        expect(changes).toEqual([]);
    });

    it('goes on to the next media, and uses a credit for all', async () => {
        await mount({ value, props: { properties } });
        const dialog = await open('stage.jpg');
        expect(dialog.getByRole('status').textContent?.trim()).toBe('stage.jpg, file 1 of 3');
        // One beside the caption and one beside the credit, and none beside the alternative text.
        const [, credit, ...others] = dialog.getAllByRole('button', { name: 'Use for all 3 files' });
        expect(others).toEqual([]);
        fireEvent.click(credit!);
        await dialog.findByText('Credit used for all 3 files.');

        fireEvent.click(dialog.getByRole('button', { name: 'Next' }));
        await dialog.findByText('crowd.jpg, file 2 of 3');
        expect(dialog.getByRole('textbox', { name: 'Credit' })).toHaveProperty('value', 'Lan Phan');
        fireEvent.click(dialog.getByRole('checkbox', { name: 'Decorative image' }));
        await waitFor(() =>
            expect(dialog.getByRole('textbox', { name: 'Alternative text' })).toHaveProperty('disabled', true),
        );
        fireEvent.click(dialog.getByRole('button', { name: 'Next' }));
        await dialog.findByText('programme.pdf, file 3 of 3');
        // A document has no alternative text, and the end of the list leaves the focus on the other button.
        expect(dialog.queryByRole('textbox', { name: 'Alternative text' })).toBeNull();
        await waitFor(() =>
            expect(document.activeElement).toBe(dialog.getByRole('button', { name: 'Previous' })),
        );

        fireEvent.click(dialog.getByRole('button', { name: 'Done' }));
        expect(changes.at(-1)).toEqual([
            value[0],
            { ...crowd, properties: { ...none, credit: 'Lan Phan' }, decorative: true },
            { ...programme, properties: { caption: null, credit: 'Lan Phan' } },
        ]);
    });

    it('describes a file that has just uploaded and one that the user chose', async () => {
        const options = {
            search: () => Promise.resolve([]),
            labels: () =>
                Promise.resolve([
                    {
                        ...hall,
                        props: { mimeType: 'image/jpeg', properties: { ...none, alt: 'The hall' }, decorative: false },
                    },
                ]),
        };
        const { picker } = await mount({
            value: [{ existing: hall.value, name: 'Venue hall' }],
            props: { properties },
            options,
        });
        choose(picker, photo());
        await waitFor(() => expect(changes.at(-1)?.at(-1)).toEqual({ upload: 'token-1', name: 'crowd' }));

        const dialog = await open('crowd');
        type(dialog.getByRole('textbox', { name: 'Alternative text' }), 'The crowd');
        fireEvent.click(dialog.getByRole('button', { name: 'Previous' }));
        await dialog.findByText('Venue hall, file 1 of 2');
        expect(dialog.getByRole('textbox', { name: 'Alternative text' })).toHaveProperty('value', 'The hall');
        fireEvent.click(dialog.getByRole('button', { name: 'Done' }));
        expect(changes.at(-1)).toEqual([
            { existing: hall.value, name: 'Venue hall' },
            { upload: 'token-1', name: 'crowd', properties: { ...none, alt: 'The crowd' }, decorative: false },
        ]);
    });

    it('describes an image whose type the browser does not know', async () => {
        const { picker } = await mount({ value: [], props: { properties } });
        choose(picker, photo('hall.heic', 2048, ''));
        await waitFor(() => expect(changes.at(-1)?.at(-1)).toEqual({ upload: 'token-1', name: 'hall' }));
        const dialog = await open('hall');
        expect(dialog.getByRole('textbox', { name: 'Alternative text' })).toBeTruthy();
    });

    it("takes the Enter of an input's text, and leaves an input method its own", async () => {
        await mount({ value, props: { properties } });
        const dialog = await open('stage.jpg');
        const input = dialog.getByRole('textbox', { name: 'Alternative text' });
        type(input, '満員の');
        fireEvent.keyDown(input, { key: 'Enter', isComposing: true });
        fireEvent.keyDown(input, { key: 'Enter', keyCode: 229 });
        expect(changes).toEqual([]);

        fireEvent.keyDown(input, { key: 'Enter' });
        expect(changes.at(-1)?.[0]).toEqual({
            ...stage,
            properties: { ...none, alt: '満員の', credit: 'Lan Phan' },
            decorative: false,
        });
    });

    it('marks the media that lack a text', async () => {
        await mount({
            value: [
                { ...stage, properties: { ...none, credit: 'Lan Phan' }, decorative: false },
                { ...crowd, properties: { ...none, alt: 'A crowd' }, decorative: true },
            ],
            props: { properties: properties.map((property) => ({ ...property, required: true })) },
        });
        const [first, second] = screen.getAllByRole('listitem');
        expect(first!.textContent).toContain('Lan Phan');
        expect(first!.textContent).toContain('No alternative text');
        expect(first!.textContent).toContain('Caption is missing');
        expect(second!.textContent).toContain('Decorative image');
        expect(second!.textContent).not.toContain('No alternative text');
        expect(second!.textContent).toContain('Credit is missing');
    });

    it('takes a text in each language, and leaves one in another form alone', async () => {
        const translated = properties.map((property) => ({ ...property, translatable: property.key === 'alt' }));
        await mount({
            value: [{ ...stage, properties: { alt: { en: 'A full hall', vi: null }, credit: null }, decorative: false }],
            props: { properties: translated, languages },
        });
        expect(screen.getByRole('listitem').textContent).toContain('No alternative text (Vietnamese)');
        const dialog = await open('stage.jpg');
        const own = dialog.getByRole('textbox', { name: 'Alternative text (Vietnamese)' });
        expect(own.lang).toBe('vi');
        expect(dialog.getByRole('textbox', { name: 'Caption' })).toHaveProperty('disabled', true);
        type(own, 'Hội trường kín chỗ');
        fireEvent.click(dialog.getByRole('button', { name: 'Done' }));
        expect(changes.at(-1)).toEqual([
            {
                ...stage,
                properties: { alt: { en: 'A full hall', vi: 'Hội trường kín chỗ' }, credit: null },
                decorative: false,
            },
        ]);
    });

    it('offers no window without texts to edit', async () => {
        await mount();
        expect(screen.queryByRole('button', { name: 'Edit details of stage.jpg' })).toBeNull();
    });

    it('is accessible', async () => {
        await mount({ value, props: { properties } });
        await open('stage.jpg');
        const { violations } = await axe.run(document.body, {
            rules: { 'color-contrast': { enabled: false }, region: { enabled: false } },
        });
        expect(violations).toEqual([]);
    });
});
