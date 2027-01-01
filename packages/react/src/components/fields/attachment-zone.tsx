import { FileInput, FileInputDropzone, type FileInputController } from '@ui-sdk/react/file-input';
import type { ReactNode } from 'react';

// File Input holds no file of its own: each goes to the upload as it comes.
const NO_FILES: File[] = [];

type Props = {
    // The editor's text, which takes what the user pastes into it.
    id: string;
    // The types that the field takes, by default any image.
    types?: string[];
    // An editor that attaches nothing still stops a dropped file, which the browser would open in place of the form.
    disabled: boolean;
    // Opens the picker.
    controller: FileInputController;
    onFiles: (files: File[], dropped?: DragEvent) => void;
    // With a file of another type, or without one as the user adds files that the field takes.
    onRefuse: (file?: File) => void;
    children: ReactNode;
};

// The editor in it attaches the files that the user picks, pastes into its text or drops on it. File Input leaves a
// paste of text alone, even with a picture beside it, as a spreadsheet copies its cells.
export function AttachmentZone({ id, types, disabled, controller, onFiles, onRefuse, children }: Props) {
    return (
        <FileInput
            controller={controller}
            value={NO_FILES}
            multiple
            disabled={disabled}
            accept={types?.join(',') || 'image/*'}
            onValueChange={(_, details) => {
                if (details.rejected.length === 0) onRefuse();
                onFiles(details.added, details.reason === 'drop' ? details.event : undefined);
            }}
            onReject={(rejected) => onRefuse(rejected[0]?.file)}
            announcement={() => null}
            className="relative"
        >
            <FileInputDropzone pasteTarget={() => document.getElementById(id)} className="group/attachments">
                {children}
            </FileInputDropzone>
        </FileInput>
    );
}
