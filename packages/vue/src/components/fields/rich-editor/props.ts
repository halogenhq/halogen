import type { RichEditor, UploadTarget } from '@halogenhq/core';
import type { ControlProps } from '@/components/fields/props';

export type RichEditorProps = ControlProps<RichEditor> & {
    // An attachment's token binds to it. Without it, the editor attaches no file.
    target?: UploadTarget;
    // The field's name, or in a repeater's items, as `speakers.bio`.
    path?: string;
    // The record's images, by path.
    urls?: Record<string, string>;
    // The form doesn't save until the returned function ends the upload.
    trackUpload?: () => () => void;
    // The editor searches mentions and previews blocks under it.
    resourceUrl?: string;
    recordKey?: string;
};
