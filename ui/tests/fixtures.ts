import catalog from '../lang/en.json';
import schema from '../resources/js/halogen/media-upload.schema.json';
import type { MediaUploadProps, MediaUploadValue } from '../resources/js/halogen/media-upload.schema';

// The element's words as the servers send them, from the plugin's catalog.
export const labels = Object.fromEntries(
    schema.$defs.MediaUploadLabels.required.map((key) => [key, catalog[key as keyof typeof catalog]]),
) as MediaUploadProps['labels'];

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

export const photos: MediaUploadValue = [stage, programme];

export function uploadField(props: Partial<MediaUploadProps> = {}) {
    return {
        component: 'MediaUpload',
        custom: 'field' as const,
        name: 'photos',
        label: 'Photos',
        required: false,
        props: {
            collection: 'gallery',
            maxFiles: 12,
            acceptedFileTypes: ['image/jpeg', 'image/png', 'application/pdf'],
            maxSize: 10240,
            image: true,
            preview: null,
            reorderable: true,
            editable: true,
            labels,
            ...props,
        },
    };
}
