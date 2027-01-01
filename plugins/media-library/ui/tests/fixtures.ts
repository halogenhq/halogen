import type { MediaTextsProps } from '../resources/js/halogen/media-texts.schema';
import type { MediaUploadProps, MediaUploadValue } from '../resources/js/halogen/media-upload.schema';

// The element's words as the servers send them.
export const labels: MediaUploadProps['labels'] = {
    drop: 'Drop files here, or',
    browse: 'browse',
    maxSize: 'up to :size each',
    maxFiles: 'up to :count files',
    rename: 'Name of :name',
    uploading: 'Uploading :name',
    remove: 'Remove :name',
    moveUp: 'Move :name up',
    moveDown: 'Move :name down',
    crop: 'Crop :name',
    cropped: 'Cropped',
    cropHelp: 'Drag the selection or its corners, or give its place in pixels of the original.',
    cropLeft: 'Left',
    cropTop: 'Top',
    cropWidth: 'Width',
    cropHeight: 'Height',
    cropApply: 'Apply',
    cropRemove: 'Remove the crop',
    close: 'Close',
    cropCancel: 'Cancel',
    cropLoading: 'Loading the image',
    cropFailed: "The image couldn't be read.",
    tooLarge: 'The file is larger than :size.',
    wrongType: "The collection doesn't take this type of file.",
    tooMany: 'The collection holds up to :count file.|The collection holds up to :count files.',
    failed: "The file couldn't be uploaded.",
    uploaded: ':name uploaded.',
    removed: ':name removed.',
    moved: ':name moved to place :position of :count.',
    existing: 'Choose existing files',
    existingSearch: 'Search by name',
    existingFound: 'Files found: :count',
    existingNewest: 'The newest :count file. Search for older ones.|The newest :count files. Search for older ones.',
    existingTooMany: 'Choose up to :count file.|Choose up to :count files.',
    existingNone: 'No files match.',
    existingFailed: "The files couldn't be loaded.",
    existingChosen: 'Chosen: :count',
    existingAdd: 'Add',
    existingCancel: 'Cancel',
    existingAdded: ':name added.',
    decorative: 'Decorative image',
    decorativeHelp: 'A screen reader skips it.',
    notEditable: "The application keeps this text in another form, so it can't be edited here.",
    details: 'Edit details of :name',
    detailsPlace: ':name, file :position of :count',
    detailsPrevious: 'Previous',
    detailsNext: 'Next',
    detailsDone: 'Done',
    detailsCancel: 'Cancel',
    detailsName: 'Name',
    detailsForAll: 'Use for all :count files',
    detailsUsedForAll: ':property used for all :count files.',
    noAlternativeText: 'No alternative text',
    textMissing: ':property is missing',
};

export const stage = {
    uuid: '9b2f6c1e-6f0a-4d6e-9a43-2f1f3b0c5d11',
    name: 'stage.jpg',
    fileName: 'stage.jpg',
    mimeType: 'image/jpeg',
    size: 482113,
    url: 'https://media.example.com/stage-thumb.jpg',
    original: 'https://media.example.com/stage.jpg',
};

export const programme = {
    uuid: '0c6d0a6e-5b1e-4f0e-8d0a-7b9c2e4f6a22',
    name: 'programme.pdf',
    fileName: 'programme.pdf',
    mimeType: 'application/pdf',
    size: 120000,
    url: null,
};

export const hall = {
    value: '5f0e6c2a-1c55-4a0e-9d1b-6f7e0d3b8c33',
    label: 'Venue hall',
    description: 'hall.jpg',
    image: 'https://media.example.com/hall-thumb.jpg',
};

export const logo = {
    value: '7a1d2b9c-3e44-4f7b-8c2d-1a9b8e7f6d44',
    label: 'Logo',
    description: 'logo.pdf',
};

export const photos: MediaUploadValue = [stage, programme];

export function uploadField(props: Partial<MediaUploadProps> = {}) {
    return {
        component: {
            component: 'MediaUpload',
            custom: 'field' as const,
            name: 'photos',
            label: 'Photos',
            required: false,
        },
        props: {
            collection: 'gallery',
            maxFiles: 12,
            acceptedFileTypes: ['image/jpeg', 'image/png', 'application/pdf'],
            maxSize: 10240,
            image: true,
            preview: null,
            reorderable: true,
            editable: true,
            existing: false,
            properties: [],
            languages: [],
            labels,
            ...props,
        },
    };
}

const text = { helperText: null, multiline: false, maxLength: 255, required: false, translatable: false };

export const properties: MediaUploadProps['properties'] = [
    { ...text, key: 'alt', label: 'Alternative text', required: true, decorative: true },
    { ...text, key: 'caption', label: 'Caption', multiline: true, maxLength: 1000, decorative: false },
    { ...text, key: 'credit', label: 'Credit', helperText: 'Who took it.', decorative: false },
];

export const languages: MediaUploadProps['languages'] = [
    { code: 'en', label: 'English' },
    { code: 'vi', label: 'Vietnamese' },
];

export function textsField(props: Partial<MediaTextsProps> = {}) {
    const { decorative, decorativeHelp, notEditable } = labels;
    return {
        component: {
            component: 'MediaTexts',
            custom: 'field' as const,
            name: 'texts',
            label: 'Texts',
            required: false,
        },
        props: { properties, languages: [], labels: { decorative, decorativeHelp, notEditable }, ...props },
    };
}
