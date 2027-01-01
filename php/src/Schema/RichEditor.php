<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class RichEditor extends WireObject implements BuiltinComponent
{
    protected const array TAGS = ['component' => 'RichEditor'];

    protected const array SPREADS = ['fieldBase'];

    /**
     * @param  list<RichEditorBlock>|Absent  $customBlocks
     * @param  list<string>|Absent  $extensions
     * @param  list<string>  $fileAttachmentsAcceptedFileTypes
     * @param  Map<list<RichEditorTool>>|Absent  $floatingToolbars
     * @param  list<string>|Absent  $linkProtocols
     * @param  list<MergeTag>|Absent  $mergeTags
     * @param  list<TextColor>|Absent  $textColors
     * @param  list<list<RichEditorTool|ToolbarButtonGroup>>  $toolbarButtons
     */
    public function __construct(
        public FieldBase $fieldBase,
        public array $fileAttachmentsAcceptedFileTypes,
        public array $toolbarButtons,
        public bool|Absent $collaborative = Absent::Property,
        public array|Absent $customBlocks = Absent::Property,
        public array|Absent $extensions = Absent::Property,
        public int|Absent $fileAttachmentsMaxSize = Absent::Property,
        public Map|Absent $floatingToolbars = Absent::Property,
        public bool|Absent $json = Absent::Property,
        public array|Absent $linkProtocols = Absent::Property,
        public string|Absent $maxHeight = Absent::Property,
        public int|Absent $maxLength = Absent::Property,
        public bool|Absent $mentions = Absent::Property,
        public array|Absent $mergeTags = Absent::Property,
        public string|Absent $minHeight = Absent::Property,
        public int|Absent $minLength = Absent::Property,
        public bool|Absent $nullable = Absent::Property,
        public bool|Absent $resizableImages = Absent::Property,
        public array|Absent $textColors = Absent::Property,
        public bool|Absent $withoutStickyToolbar = Absent::Property,
    ) {}
}
