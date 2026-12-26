import { isBuiltin, richTextLines, type DateRangePicker, type FieldComponent, type FileUpload } from '@halogenhq/core';
import type { FormDataConvertible } from '@inertiajs/core';
import { use } from 'react';
import { LabelsInside } from '@/components/fields/field-label';
import { FieldLegend, FieldSet } from '@/components/ui/field';
import { Skeleton } from '@/components/ui/skeleton';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

// The padding is the toolbar's rows and the box's edges.
const EDITOR_HEIGHTS = {
    RichEditor: 'min-h-(--editor-min-height) pt-11.75 pointer-coarse:pt-15.75',
    MarkdownEditor: 'min-h-(--editor-min-height) pt-11.75',
    CodeEditor: 'min-h-(--code-editor-min-height) pt-0.5',
};

// The avatar's zone is a row beside its portrait, and an empty one of any other layout has its icon above its words.
function fileFieldHeight({ avatar }: FileUpload, value: FormDataConvertible) {
    const isEmpty = Array.isArray(value) ? value.length === 0 : !value;
    if (avatar) return 'h-18';
    return isEmpty ? 'h-38' : 'h-27';
}

const BOX = 'h-8 rounded-lg pointer-coarse:h-11';

// Placeholders of what loads from a chunk of its own, as high as what they stand in for.
export function ControlPlaceholder() {
    return <Skeleton aria-hidden="true" className={BOX} />;
}

// A control's that draws its label inside its box.
function LabelledPlaceholder({ label }: { label: string }) {
    return (
        <Skeleton className={cn(BOX, 'flex items-center ps-2 pe-37 text-sm font-medium whitespace-nowrap')}>
            {label}
        </Skeleton>
    );
}

// A control's within its field's frame. An editor's is as tall as the editor starts, with its toolbar and its text, which
// a locked rich editor shows alone. A file field's is as its zone, with the row of a file that it holds, and as a
// control's while it is locked.
export function FramedPlaceholder({
    component,
    value,
    disabled,
    labelInside,
}: {
    component: FieldComponent;
    value: FormDataConvertible;
    disabled: boolean;
    labelInside: boolean;
}) {
    const t = useTranslator();
    if (labelInside) return <LabelledPlaceholder label={component.label} />;
    const locked = disabled || !!component.readOnly;
    switch (component.component) {
        case 'RichEditor':
        case 'MarkdownEditor':
        case 'CodeEditor': {
            const isText = component.component === 'RichEditor';
            return (
                <Skeleton
                    role="status"
                    className={cn(
                        'box-content rounded-lg',
                        isText && locked ? 'p-px' : EDITOR_HEIGHTS[component.component],
                    )}
                    style={{
                        minHeight:
                            'minHeight' in component && !(isText && locked)
                                ? (component.minHeight ?? undefined)
                                : undefined,
                    }}
                >
                    <span className="sr-only">{t('forms.fields.editor.loading', { label: component.label })}</span>
                    {isText && <TextPlaceholder value={value} />}
                </Skeleton>
            );
        }
        case 'FileUpload':
            if (locked) return <ControlPlaceholder />;
            return <Skeleton aria-hidden="true" className={cn('rounded-lg', fileFieldHeight(component, value))} />;
        default:
            return <ControlPlaceholder />;
    }
}

// The room of a rich editor's text, in its type.
function TextPlaceholder({ value }: { value: FormDataConvertible }) {
    return (
        <div aria-hidden="true" className="invisible rich-content px-2.5 py-2 max-md:text-base/relaxed">
            {richTextLines(value).map(({ tag: Line, text }, index) => (
                <Line key={index}>{text}</Line>
            ))}
        </div>
    );
}

export function RangeFieldPlaceholder({ component }: { component: DateRangePicker }) {
    const labelsInside = use(LabelsInside);
    return (
        <FieldSet className="gap-2">
            <FieldLegend variant="label" className={component.hiddenLabel ? 'sr-only' : undefined}>
                {component.label}
            </FieldLegend>
            <div aria-hidden="true" className="flex flex-wrap items-start gap-x-3 gap-y-2">
                {component.children.map(
                    (child) =>
                        isBuiltin(child) &&
                        child.component === 'DateTimePicker' &&
                        (labelsInside ? (
                            <LabelledPlaceholder key={child.name} label={child.label} />
                        ) : (
                            <div key={child.name} className="flex min-w-40 flex-col gap-1.5">
                                <span className="flex min-h-5 items-center text-sm font-medium">{child.label}</span>
                                <ControlPlaceholder />
                            </div>
                        )),
                )}
            </div>
        </FieldSet>
    );
}
