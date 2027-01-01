import { followFiles } from '@halogenhq/core';
import type { ShownFile } from '@halogenhq/core/files';
import { memo, useEffect, useEffectEvent, useState } from 'react';
import { useFileViewer } from '@/components/files/use-file-viewer';

// The layout's viewer of the file that an action's run answers with, which outlives the modal that ran it.
export const ActionFile = memo(function ActionFile() {
    const [files, setFiles] = useState<ShownFile[]>([]);
    const { opener, viewer } = useFileViewer(files);
    const show = useEffectEvent((file: ShownFile) => {
        setFiles([file]);
        opener(0).onClick();
    });
    useEffect(() => followFiles((file) => show(file)), []);
    return viewer;
});
