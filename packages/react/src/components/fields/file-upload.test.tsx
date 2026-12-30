// @vitest-environment jsdom
import { cleanup, screen } from '@testing-library/react';
import { afterEach, describe, expect, it } from 'vitest';
import { FileUploadField as BareFileUploadField } from '@/components/fields/file-upload';
import { base, controlled, framed } from '@/test/fields';

const FileUploadField = framed(BareFileUploadField);

afterEach(cleanup);

describe('FileUploadField', () => {
    it('takes no file without a target, as a form that has nothing to upload for', () => {
        controlled(['a.pdf'], (props) => (
            <FileUploadField component={{ ...base, name: 'gallery', multiple: true }} {...props} />
        ));
        expect(screen.getByText('a.pdf')).toBeTruthy();
        expect(screen.queryByText('browse')).toBeNull();
    });
});
