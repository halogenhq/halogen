<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class MarkdownEditor extends WireObject implements BuiltinComponent
{
    protected const array TAGS = ['component' => 'MarkdownEditor'];

    protected const array SPREADS = ['fieldBase'];

    /**
     * @param  list<string>|Absent  $fileAttachmentsAcceptedFileTypes
     * @param  list<list<MarkdownEditorTool>>  $toolbarButtons
     */
    public function __construct(
        public FieldBase $fieldBase,
        public array $toolbarButtons,
        public array|Absent $fileAttachmentsAcceptedFileTypes = Absent::Property,
        public int|Absent $fileAttachmentsMaxSize = Absent::Property,
        public string|Absent $maxHeight = Absent::Property,
        public int|Absent $maxLength = Absent::Property,
        public string|Absent $minHeight = Absent::Property,
        public int|Absent $minLength = Absent::Property,
        public bool|Absent $nullable = Absent::Property,
    ) {}
}
